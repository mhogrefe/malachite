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
    gaussian_rational_unsigned_pair_gen_var_1,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_2,
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_3,
    gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1,
    gaussian_rational_unsigned_unsigned_triple_gen_var_1,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_arg_gaussian_rational_prec_round() {
    let test = |x: &str, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm),
            ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, Floor, "-1.0", Less);
    test("3/5-4i/7", 1, Ceiling, "-0.50", Greater);
    test("3/5-4i/7", 1, Down, "-0.50", Greater);
    test("3/5-4i/7", 1, Up, "-1.0", Less);
    test("3/5-4i/7", 1, Nearest, "-1.0", Less);
    test(
        "3/5-4i/7",
        100,
        Floor,
        "-0.7610127542247297726071758336213",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Ceiling,
        "-0.76101275422472977260717583362052",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Down,
        "-0.76101275422472977260717583362052",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Up,
        "-0.7610127542247297726071758336213",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Nearest,
        "-0.76101275422472977260717583362052",
        Greater,
    );
    test("3/5-4i/7", 20, Floor, "-0.7610130", Less);
    test("3/5-4i/7", 20, Ceiling, "-0.76101208", Greater);
    test("3/5-4i/7", 20, Down, "-0.76101208", Greater);
    test("3/5-4i/7", 20, Up, "-0.7610130", Less);
    test("3/5-4i/7", 20, Nearest, "-0.7610130", Less);
    test("0", 10, Nearest, "0.0", Equal);
    test("0", 10, Ceiling, "0.0", Equal);
    test("1", 10, Nearest, "0.0", Equal);
    test("1", 10, Ceiling, "0.0", Equal);
    test("-1", 10, Nearest, "3.141", Less);
    test("-1", 10, Ceiling, "3.1445", Greater);
    test("i", 10, Nearest, "1.570", Less);
    test("i", 10, Ceiling, "1.5723", Greater);
    test("-i", 10, Nearest, "-1.570", Greater);
    test("-i", 10, Ceiling, "-1.570", Greater);
    test("2", 10, Nearest, "0.0", Equal);
    test("2", 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 10, Nearest, "0.9277", Greater);
    test("3/5+4i/5", 10, Ceiling, "0.9277", Greater);
    test("-3/4+i", 10, Nearest, "2.2148", Greater);
    test("-3/4+i", 10, Ceiling, "2.2148", Greater);
    test("-3/4-i", 10, Nearest, "-2.2148", Less);
    test("-3/4-i", 10, Ceiling, "-2.211", Greater);
    test("4/9", 10, Nearest, "0.0", Equal);
    test("4/9", 10, Ceiling, "0.0", Equal);
    test("-4/9", 10, Nearest, "3.141", Less);
    test("-4/9", 10, Ceiling, "3.1445", Greater);
    test("-4i/9", 10, Nearest, "-1.570", Greater);
    test("-4i/9", 10, Ceiling, "-1.570", Greater);
    test("1/3", 10, Nearest, "0.0", Equal);
    test("1/3", 10, Ceiling, "0.0", Equal);
    test("-1/3", 10, Nearest, "3.141", Less);
    test("-1/3", 10, Ceiling, "3.1445", Greater);
    test("2i/3", 10, Nearest, "1.570", Less);
    test("2i/3", 10, Ceiling, "1.5723", Greater);
    test("-1/3+i/3", 10, Nearest, "2.3555", Less);
    test("-1/3+i/3", 10, Ceiling, "2.359", Greater);
    test("-1/3-i/3", 10, Nearest, "-2.3555", Greater);
    test("-1/3-i/3", 10, Ceiling, "-2.3555", Greater);
    test("100/3-1000i/7", 10, Nearest, "-1.3418", Less);
    test("100/3-1000i/7", 10, Ceiling, "-1.340", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Nearest,
        "-1.570",
        Greater,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Ceiling,
        "-1.570",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Nearest,
        "3.141",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Ceiling,
        "3.1445",
        Greater,
    );
}

#[test]
fn test_arg_gaussian_rational_prec() {
    let test = |x: &str, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, prec),
            ComplexBigExponentFloat::arg_gaussian_rational_prec(x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, "-1.0", Less);
    test(
        "3/5-4i/7",
        100,
        "-0.76101275422472977260717583362052",
        Greater,
    );
    test("3/5-4i/7", 20, "-0.7610130", Less);
    test("0", 10, "0.0", Equal);
    test("1", 10, "0.0", Equal);
    test("-1", 10, "3.141", Less);
    test("i", 10, "1.570", Less);
    test("-i", 10, "-1.570", Greater);
    test("2", 10, "0.0", Equal);
    test("3/5+4i/5", 10, "0.9277", Greater);
    test("-3/4+i", 10, "2.2148", Greater);
    test("-3/4-i", 10, "-2.2148", Less);
    test("4/9", 10, "0.0", Equal);
    test("-4/9", 10, "3.141", Less);
    test("-4i/9", 10, "-1.570", Greater);
    test("1/3", 10, "0.0", Equal);
    test("-1/3", 10, "3.141", Less);
    test("2i/3", 10, "1.570", Less);
    test("-1/3+i/3", 10, "2.3555", Less);
    test("-1/3-i/3", 10, "-2.3555", Greater);
    test("100/3-1000i/7", 10, "-1.3418", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        "-1.570",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        "3.141",
        Less,
    );
}

#[test]
fn test_arg_with_period_gaussian_rational_prec_round() {
    let test = |x: &str, u: u64, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
                &x, u, prec, rm,
            ),
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(x, u, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 360, 1, Floor, "-64.0", Less);
    test("3/5-4i/7", 360, 1, Ceiling, "-32.0", Greater);
    test("3/5-4i/7", 360, 1, Down, "-32.0", Greater);
    test("3/5-4i/7", 360, 1, Up, "-64.0", Less);
    test("3/5-4i/7", 360, 1, Nearest, "-32.0", Greater);
    test(
        "3/5-4i/7",
        360,
        100,
        Floor,
        "-43.602818972703623540489732173926",
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Ceiling,
        "-43.60281897270362354048973217388",
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Down,
        "-43.60281897270362354048973217388",
        Greater,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Up,
        "-43.602818972703623540489732173926",
        Less,
    );
    test(
        "3/5-4i/7",
        360,
        100,
        Nearest,
        "-43.60281897270362354048973217388",
        Greater,
    );
    test("3/5-4i/7", 360, 20, Floor, "-43.602844", Less);
    test("3/5-4i/7", 360, 20, Ceiling, "-43.60278", Greater);
    test("3/5-4i/7", 360, 20, Down, "-43.60278", Greater);
    test("3/5-4i/7", 360, 20, Up, "-43.602844", Less);
    test("3/5-4i/7", 360, 20, Nearest, "-43.602844", Less);
    test("0", 360, 10, Nearest, "0.0", Equal);
    test("0", 360, 10, Ceiling, "0.0", Equal);
    test("1", 360, 10, Nearest, "0.0", Equal);
    test("1", 360, 10, Ceiling, "0.0", Equal);
    test("-1", 360, 10, Nearest, "180.0", Equal);
    test("-1", 360, 10, Ceiling, "180.0", Equal);
    test("i", 360, 10, Nearest, "90.0", Equal);
    test("i", 360, 10, Ceiling, "90.0", Equal);
    test("-i", 360, 10, Nearest, "-90.0", Equal);
    test("-i", 360, 10, Ceiling, "-90.0", Equal);
    test("2", 360, 10, Nearest, "0.0", Equal);
    test("2", 360, 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 360, 10, Nearest, "53.12", Less);
    test("3/5+4i/5", 360, 10, Ceiling, "53.188", Greater);
    test("-3/4+i", 360, 10, Nearest, "126.88", Greater);
    test("-3/4+i", 360, 10, Ceiling, "126.88", Greater);
    test("-3/4-i", 360, 10, Nearest, "-126.88", Less);
    test("-3/4-i", 360, 10, Ceiling, "-126.8", Greater);
    test("4/9", 360, 10, Nearest, "0.0", Equal);
    test("4/9", 360, 10, Ceiling, "0.0", Equal);
    test("-4/9", 360, 10, Nearest, "180.0", Equal);
    test("-4/9", 360, 10, Ceiling, "180.0", Equal);
    test("-4i/9", 360, 10, Nearest, "-90.0", Equal);
    test("-4i/9", 360, 10, Ceiling, "-90.0", Equal);
    test("1/3", 360, 10, Nearest, "0.0", Equal);
    test("1/3", 360, 10, Ceiling, "0.0", Equal);
    test("-1/3", 360, 10, Nearest, "180.0", Equal);
    test("-1/3", 360, 10, Ceiling, "180.0", Equal);
    test("2i/3", 360, 10, Nearest, "90.0", Equal);
    test("2i/3", 360, 10, Ceiling, "90.0", Equal);
    test("-1/3+i/3", 360, 10, Nearest, "135.0", Equal);
    test("-1/3+i/3", 360, 10, Ceiling, "135.0", Equal);
    test("-1/3-i/3", 360, 10, Nearest, "-135.0", Equal);
    test("-1/3-i/3", 360, 10, Ceiling, "-135.0", Equal);
    test("100/3-1000i/7", 360, 10, Nearest, "-76.875", Less);
    test("100/3-1000i/7", 360, 10, Ceiling, "-76.75", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        Nearest,
        "-90.0",
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        Ceiling,
        "-89.875",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        Nearest,
        "180.0",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        Ceiling,
        "180.0",
        Greater,
    );
    test("3/5-4i/7", 0, 10, Nearest, "0.0", Equal);
    test("0", 0, 10, Nearest, "0.0", Equal);
    test("3/5-4i/7", 1, 10, Nearest, "-0.121", Greater);
    test("0", 1, 10, Nearest, "0.0", Equal);
    test("3/5-4i/7", 3, 10, Nearest, "-0.3633", Greater);
    test("0", 3, 10, Nearest, "0.0", Equal);
    test(
        "3/5-4i/7",
        18446744073709551615,
        10,
        Nearest,
        "-2.23e18",
        Greater,
    );
    test("0", 18446744073709551615, 10, Nearest, "0.0", Equal);
    test("-1/3+i/3", 360, 8, Exact, "135.0", Equal);
}

#[test]
fn test_arg_with_period_gaussian_rational_prec() {
    let test = |x: &str, u: u64, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec),
            ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x, u, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 360, 1, "-32.0", Greater);
    test(
        "3/5-4i/7",
        360,
        100,
        "-43.60281897270362354048973217388",
        Greater,
    );
    test("3/5-4i/7", 360, 20, "-43.602844", Less);
    test("0", 360, 10, "0.0", Equal);
    test("1", 360, 10, "0.0", Equal);
    test("-1", 360, 10, "180.0", Equal);
    test("i", 360, 10, "90.0", Equal);
    test("-i", 360, 10, "-90.0", Equal);
    test("2", 360, 10, "0.0", Equal);
    test("3/5+4i/5", 360, 10, "53.12", Less);
    test("-3/4+i", 360, 10, "126.88", Greater);
    test("-3/4-i", 360, 10, "-126.88", Less);
    test("4/9", 360, 10, "0.0", Equal);
    test("-4/9", 360, 10, "180.0", Equal);
    test("-4i/9", 360, 10, "-90.0", Equal);
    test("1/3", 360, 10, "0.0", Equal);
    test("-1/3", 360, 10, "180.0", Equal);
    test("2i/3", 360, 10, "90.0", Equal);
    test("-1/3+i/3", 360, 10, "135.0", Equal);
    test("-1/3-i/3", 360, 10, "-135.0", Equal);
    test("100/3-1000i/7", 360, 10, "-76.875", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        360,
        10,
        "-90.0",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        360,
        10,
        "180.0",
        Greater,
    );
    test("3/5-4i/7", 0, 10, "0.0", Equal);
    test("0", 0, 10, "0.0", Equal);
    test("3/5-4i/7", 1, 10, "-0.121", Greater);
    test("0", 1, 10, "0.0", Equal);
    test("3/5-4i/7", 3, 10, "-0.3633", Greater);
    test("0", 3, 10, "0.0", Equal);
    test("3/5-4i/7", 18446744073709551615, 10, "-2.23e18", Greater);
    test("0", 18446744073709551615, 10, "0.0", Equal);
}

#[test]
fn test_arg_pi_gaussian_rational_prec_round() {
    let test = |x: &str, prec: u64, rm, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm),
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x, prec, rm),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, Floor, "-0.25", Less);
    test("3/5-4i/7", 1, Ceiling, "-0.12", Greater);
    test("3/5-4i/7", 1, Down, "-0.12", Greater);
    test("3/5-4i/7", 1, Up, "-0.25", Less);
    test("3/5-4i/7", 1, Nearest, "-0.25", Less);
    test(
        "3/5-4i/7",
        100,
        Floor,
        "-0.24223788318168679744716517874400",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Ceiling,
        "-0.2422378831816867974471651787438",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Down,
        "-0.2422378831816867974471651787438",
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        Up,
        "-0.24223788318168679744716517874400",
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        Nearest,
        "-0.2422378831816867974471651787438",
        Greater,
    );
    test("3/5-4i/7", 20, Floor, "-0.2422380", Less);
    test("3/5-4i/7", 20, Ceiling, "-0.24223781", Greater);
    test("3/5-4i/7", 20, Down, "-0.24223781", Greater);
    test("3/5-4i/7", 20, Up, "-0.2422380", Less);
    test("3/5-4i/7", 20, Nearest, "-0.24223781", Greater);
    test("0", 10, Nearest, "0.0", Equal);
    test("0", 10, Ceiling, "0.0", Equal);
    test("1", 10, Nearest, "0.0", Equal);
    test("1", 10, Ceiling, "0.0", Equal);
    test("-1", 10, Nearest, "1.0", Equal);
    test("-1", 10, Ceiling, "1.0", Equal);
    test("i", 10, Nearest, "0.50", Equal);
    test("i", 10, Ceiling, "0.50", Equal);
    test("-i", 10, Nearest, "-0.50", Equal);
    test("-i", 10, Ceiling, "-0.50", Equal);
    test("2", 10, Nearest, "0.0", Equal);
    test("2", 10, Ceiling, "0.0", Equal);
    test("3/5+4i/5", 10, Nearest, "0.29541", Greater);
    test("3/5+4i/5", 10, Ceiling, "0.29541", Greater);
    test("-3/4+i", 10, Nearest, "0.7051", Greater);
    test("-3/4+i", 10, Ceiling, "0.7051", Greater);
    test("-3/4-i", 10, Nearest, "-0.7051", Less);
    test("-3/4-i", 10, Ceiling, "-0.70410", Greater);
    test("4/9", 10, Nearest, "0.0", Equal);
    test("4/9", 10, Ceiling, "0.0", Equal);
    test("-4/9", 10, Nearest, "1.0", Equal);
    test("-4/9", 10, Ceiling, "1.0", Equal);
    test("-4i/9", 10, Nearest, "-0.50", Equal);
    test("-4i/9", 10, Ceiling, "-0.50", Equal);
    test("1/3", 10, Nearest, "0.0", Equal);
    test("1/3", 10, Ceiling, "0.0", Equal);
    test("-1/3", 10, Nearest, "1.0", Equal);
    test("-1/3", 10, Ceiling, "1.0", Equal);
    test("2i/3", 10, Nearest, "0.50", Equal);
    test("2i/3", 10, Ceiling, "0.50", Equal);
    test("-1/3+i/3", 10, Nearest, "0.75", Equal);
    test("-1/3+i/3", 10, Ceiling, "0.75", Equal);
    test("-1/3-i/3", 10, Nearest, "-0.75", Equal);
    test("-1/3-i/3", 10, Ceiling, "-0.75", Equal);
    test("100/3-1000i/7", 10, Nearest, "-0.42725", Less);
    test("100/3-1000i/7", 10, Ceiling, "-0.4268", Greater);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Nearest,
        "-0.50",
        Less,
    );
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        Ceiling,
        "-0.49951",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Nearest,
        "1.0",
        Greater,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        Ceiling,
        "1.0",
        Greater,
    );
    test("-1/3+i/3", 2, Exact, "0.75", Equal);
}

#[test]
fn test_arg_pi_gaussian_rational_prec() {
    let test = |x: &str, prec: u64, out: &str, o_out: Ordering| {
        let x = GaussianRational::from_str(x).unwrap();
        for (y, o) in [
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, prec),
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x, prec),
        ] {
            assert!(y.is_valid());
            assert_eq!(y.to_string(), out);
            assert_eq!(o, o_out);
        }
    };
    test("3/5-4i/7", 1, "-0.25", Less);
    test(
        "3/5-4i/7",
        100,
        "-0.2422378831816867974471651787438",
        Greater,
    );
    test("3/5-4i/7", 20, "-0.24223781", Greater);
    test("0", 10, "0.0", Equal);
    test("1", 10, "0.0", Equal);
    test("-1", 10, "1.0", Equal);
    test("i", 10, "0.50", Equal);
    test("-i", 10, "-0.50", Equal);
    test("2", 10, "0.0", Equal);
    test("3/5+4i/5", 10, "0.29541", Greater);
    test("-3/4+i", 10, "0.7051", Greater);
    test("-3/4-i", 10, "-0.7051", Less);
    test("4/9", 10, "0.0", Equal);
    test("-4/9", 10, "1.0", Equal);
    test("-4i/9", 10, "-0.50", Equal);
    test("1/3", 10, "0.0", Equal);
    test("-1/3", 10, "1.0", Equal);
    test("2i/3", 10, "0.50", Equal);
    test("-1/3+i/3", 10, "0.75", Equal);
    test("-1/3-i/3", 10, "-0.75", Equal);
    test("100/3-1000i/7", 10, "-0.42725", Less);
    test(
        "1/10000000000000000000000000000000000000000-i/3",
        10,
        "-0.50",
        Less,
    );
    test(
        "-1/3+i/10000000000000000000000000000000000000000",
        10,
        "1.0",
        Greater,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[test]
#[should_panic]
fn arg_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
    );
}

#[test]
#[should_panic]
fn arg_with_period_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        360,
        0,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_fail_1() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        Floor,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_fail_2() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        Exact,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_fail_1() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[test]
#[should_panic]
fn arg_pi_gaussian_rational_prec_ref_fail_1() {
    ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn arg_gaussian_rational_prec_round_helper((x, prec, rm): (GaussianRational, u64, RoundingMode)) {
    let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::arg_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_gaussian_rational_prec_round(
        &x * GaussianRational::from(3u32),
        prec,
        rm,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm != Exact {
        let (y_1, o_1) =
            ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&y_exact, prec, rm);
        let (y_2, o_2) = y_float.arg_prec_round_ref(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_1),
            ComparableBigExponentFloatRef(&y_2)
        );
        assert_eq!(o_1, o_2);
    }
}

#[test]
fn arg_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_2()
        .test_properties(arg_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexBigExponentFloat::arg_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::arg_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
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
    let (y, o) =
        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(&x, u, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
        x.clone(),
        u,
        prec,
        rm,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round(
        &x * GaussianRational::from(3u32),
        u,
        prec,
        rm,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm != Exact {
        let (y_1, o_1) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
            &y_exact, u, prec, rm,
        );
        let (y_2, o_2) = y_float.arg_with_period_prec_round_ref(u, prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_1),
            ComparableBigExponentFloatRef(&y_2)
        );
        assert_eq!(o_1, o_2);
    }
}

#[test]
fn arg_with_period_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_unsigned_rounding_mode_quadruple_gen_var_1()
        .test_properties(arg_with_period_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_with_period_gaussian_rational_prec_helper((x, u, prec): (GaussianRational, u64, u64)) {
    let (y, o) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_ref(&x, u, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec(x.clone(), u, prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_with_period_gaussian_rational_prec_round_ref(
        &x, u, prec, Nearest,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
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
    let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, rm);
    assert!(y.is_valid());
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(x.clone(), prec, rm);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - multiplying by a positive number does not change the argument
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round(
        &x * GaussianRational::from(3u32),
        prec,
        rm,
    );
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    // - agrees with the function of a `ComplexBigExponentFloat`, if the input can be converted
    //   exactly
    let y_exact = GaussianRational::from(x.numerator_ref());
    let y_float = ComplexBigExponentFloat::from(x.numerator_ref());
    if rm != Exact {
        let (y_1, o_1) =
            ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&y_exact, prec, rm);
        let (y_2, o_2) = y_float.arg_pi_prec_round_ref(prec, rm);
        assert_eq!(
            ComparableBigExponentFloatRef(&y_1),
            ComparableBigExponentFloatRef(&y_2)
        );
        assert_eq!(o_1, o_2);
    }
}

#[test]
fn arg_pi_gaussian_rational_prec_round_properties() {
    gaussian_rational_unsigned_rounding_mode_triple_gen_var_3()
        .test_properties(arg_pi_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn arg_pi_gaussian_rational_prec_helper((x, prec): (GaussianRational, u64)) {
    let (y, o) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_ref(&x, prec);
    assert!(y.is_valid());
    let (y_alt, o_alt) = ComplexBigExponentFloat::arg_pi_gaussian_rational_prec(x.clone(), prec);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
    let (y_alt, o_alt) =
        ComplexBigExponentFloat::arg_pi_gaussian_rational_prec_round_ref(&x, prec, Nearest);
    assert_eq!(
        ComparableBigExponentFloatRef(&y_alt),
        ComparableBigExponentFloatRef(&y)
    );
    assert_eq!(o_alt, o);
}

#[test]
fn arg_pi_gaussian_rational_prec_properties() {
    gaussian_rational_unsigned_pair_gen_var_1()
        .test_properties(arg_pi_gaussian_rational_prec_helper);
}
