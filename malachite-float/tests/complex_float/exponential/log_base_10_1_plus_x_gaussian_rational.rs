// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    gaussian_rational_part_precs_and_rms_gen_var_6, gaussian_rational_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_10_1_plus_x_gaussian_rational_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = GaussianRational::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
                &x, prec_re, prec_im, rm_re, rm_im,
            ),
            ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
                x, prec_re, prec_im, rm_re, rm_im,
            ),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "3/5-4i/7",
        1,
        1,
        Floor,
        Ceiling,
        "0.12#1-0.12#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Ceiling,
        Floor,
        "0.25#1-0.25#1i",
        Greater,
        Less,
    );
    test("3/5-4i/7", 1, 1, Down, Up, "0.12#1-0.25#1i", Less, Less);
    test(
        "3/5-4i/7",
        1,
        1,
        Up,
        Down,
        "0.25#1-0.12#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        1,
        Nearest,
        Nearest,
        "0.25#1-0.12#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Floor,
        Ceiling,
        "0.12#1-0.14897340448542130460007732144137#100i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Ceiling,
        Floor,
        "0.25#1-0.14897340448542130460007732144157#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Down,
        Up,
        "0.12#1-0.14897340448542130460007732144157#100i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Up,
        Down,
        "0.25#1-0.14897340448542130460007732144137#100i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        1,
        100,
        Nearest,
        Nearest,
        "0.25#1-0.14897340448542130460007732144157#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Floor,
        Ceiling,
        "0.23018808382024210380233795171602#100-0.12#1i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Ceiling,
        Floor,
        "0.23018808382024210380233795171622#100-0.25#1i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Down,
        Up,
        "0.23018808382024210380233795171602#100-0.25#1i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Up,
        Down,
        "0.23018808382024210380233795171622#100-0.12#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        Nearest,
        Nearest,
        "0.23018808382024210380233795171622#100-0.12#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Floor,
        Ceiling,
        "0.23018789#20-0.14897340448542129#53i",
        Less,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Ceiling,
        Floor,
        "0.23018813#20-0.14897340448542132#53i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Down,
        Up,
        "0.23018789#20-0.14897340448542132#53i",
        Less,
        Less,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Up,
        Down,
        "0.23018813#20-0.14897340448542129#53i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        Nearest,
        Nearest,
        "0.23018813#20-0.14897340448542132#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, Down, Up, "0.0", Equal, Equal);
    test("0", 10, 5, Up, Down, "0.0", Equal, Equal);
    test("0", 10, 5, Nearest, Nearest, "0.0", Equal, Equal);
    test("1", 10, 5, Down, Up, "0.30078#10", Less, Equal);
    test("1", 10, 5, Up, Down, "0.30127#10", Greater, Equal);
    test("1", 10, 5, Nearest, Nearest, "0.30127#10", Greater, Equal);
    test("-1", 10, 5, Down, Up, "-Infinity", Equal, Equal);
    test("-1", 10, 5, Up, Down, "-Infinity", Equal, Equal);
    test("-1", 10, 5, Nearest, Nearest, "-Infinity", Equal, Equal);
    test("i", 10, 5, Down, Up, "0.15039#10+0.344#5i", Less, Greater);
    test("i", 10, 5, Up, Down, "0.15063#10+0.328#5i", Greater, Less);
    test(
        "i",
        10,
        5,
        Nearest,
        Nearest,
        "0.15063#10+0.344#5i",
        Greater,
        Greater,
    );
    test("-1+i", 10, 5, Down, Up, "0.688#5i", Equal, Greater);
    test("-1+i", 10, 5, Up, Down, "0.656#5i", Equal, Less);
    test("-1+i", 10, 5, Nearest, Nearest, "0.688#5i", Equal, Greater);
    test("-1-i", 10, 5, Down, Up, "-0.688#5i", Equal, Less);
    test("-1-i", 10, 5, Up, Down, "-0.656#5i", Equal, Greater);
    test("-1-i", 10, 5, Nearest, Nearest, "-0.688#5i", Equal, Less);
    test("-2", 10, 5, Down, Up, "1.38#5i", Equal, Greater);
    test("-2", 10, 5, Up, Down, "1.31#5i", Equal, Less);
    test("-2", 10, 5, Nearest, Nearest, "1.38#5i", Equal, Greater);
    test("2", 10, 5, Down, Up, "0.47705#10", Less, Equal);
    test("2", 10, 5, Up, Down, "0.47754#10", Greater, Equal);
    test("2", 10, 5, Nearest, Nearest, "0.47705#10", Less, Equal);
    test(
        "3/5+4i/5",
        10,
        5,
        Down,
        Up,
        "0.25244#10+0.203#5i",
        Less,
        Greater,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Up,
        Down,
        "0.25293#10+0.195#5i",
        Greater,
        Less,
    );
    test(
        "3/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.25244#10+0.203#5i",
        Less,
        Greater,
    );
    test("-2/5+4i/5", 10, 5, Down, Up, "0.406#5i", Equal, Greater);
    test("-2/5+4i/5", 10, 5, Up, Down, "0.391#5i", Equal, Less);
    test(
        "-2/5+4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "0.406#5i",
        Equal,
        Greater,
    );
    test("-8/5-4i/5", 10, 5, Down, Up, "-0.969#5i", Equal, Less);
    test("-8/5-4i/5", 10, 5, Up, Down, "-0.938#5i", Equal, Greater);
    test(
        "-8/5-4i/5",
        10,
        5,
        Nearest,
        Nearest,
        "-0.969#5i",
        Equal,
        Less,
    );
    test("1/3", 10, 5, Down, Up, "0.12488#10", Less, Equal);
    test("1/3", 10, 5, Up, Down, "0.12500#10", Greater, Equal);
    test("1/3", 10, 5, Nearest, Nearest, "0.12488#10", Less, Equal);
    test("-1/3", 10, 5, Down, Up, "-0.17603#10", Greater, Equal);
    test("-1/3", 10, 5, Up, Down, "-0.17627#10", Less, Equal);
    test(
        "-1/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.17603#10",
        Greater,
        Equal,
    );
    test(
        "-4/3",
        10,
        5,
        Down,
        Up,
        "-0.47705#10+1.38#5i",
        Greater,
        Greater,
    );
    test("-4/3", 10, 5, Up, Down, "-0.47754#10+1.31#5i", Less, Less);
    test(
        "-4/3",
        10,
        5,
        Nearest,
        Nearest,
        "-0.47705#10+1.38#5i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Down,
        Up,
        "0.61816#10-0.0352#5i",
        Less,
        Less,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Up,
        Down,
        "0.61914#10-0.0332#5i",
        Greater,
        Greater,
    );
    test(
        "22/7-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "0.61914#10-0.0352#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Down,
        Up,
        "2.1705e-21#10+4.37e-11#5i",
        Less,
        Greater,
    );
    test(
        "i/10000000000",
        10,
        5,
        Up,
        Down,
        "2.1738e-21#10+4.18e-11#5i",
        Greater,
        Less,
    );
    test(
        "i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "2.1705e-21#10+4.37e-11#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Down,
        Up,
        "0.30078#10+2.18e-11#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Up,
        Down,
        "0.30127#10+2.09e-11#5i",
        Greater,
        Less,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.30127#10+2.18e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "1.3506e-61#10-3.45e-31#5i",
        Less,
        Less,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "1.3522e-61#10-3.33e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "1.3506e-61#10-3.45e-31#5i",
        Less,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "0.30078#10+1.73e-31#5i",
        Less,
        Greater,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "0.30127#10+1.66e-31#5i",
        Greater,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "0.30127#10+1.73e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Down,
        Up,
        "-3.4243e-31#10",
        Greater,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Up,
        Down,
        "-3.4282e-31#10",
        Less,
        Equal,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        Nearest,
        Nearest,
        "-3.4243e-31#10",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Down,
        Up,
        "30.000#10-1.48e-31#5i",
        Less,
        Less,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Up,
        Down,
        "30.031#10-1.42e-31#5i",
        Greater,
        Greater,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        Nearest,
        Nearest,
        "30.000#10-1.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Down,
        Up,
        "29.969#10+1.38#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Up,
        Down,
        "30.000#10+1.31#5i",
        Greater,
        Less,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        Nearest,
        Nearest,
        "30.000#10+1.38#5i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Down,
        Up,
        "0.25244#10+0.203#5i",
        Less,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Up,
        Down,
        "0.25293#10+0.195#5i",
        Greater,
        Less,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        Nearest,
        Nearest,
        "0.25244#10+0.203#5i",
        Less,
        Greater,
    );
    test(
        "2+i",
        10,
        5,
        Down,
        Up,
        "0.50000#10+0.141#5i",
        Equal,
        Greater,
    );
    test("2+i", 10, 5, Up, Down, "0.50000#10+0.133#5i", Equal, Less);
    test(
        "2+i",
        10,
        5,
        Nearest,
        Nearest,
        "0.50000#10+0.141#5i",
        Equal,
        Greater,
    );
    test("-999/1000", 10, 5, Down, Up, "-3.0000#10", Equal, Equal);
    test("-999/1000", 10, 5, Up, Down, "-3.0000#10", Equal, Equal);
    test(
        "-999/1000",
        10,
        5,
        Nearest,
        Nearest,
        "-3.0000#10",
        Equal,
        Equal,
    );
    test(
        "-7/10+i/10",
        10,
        5,
        Down,
        Up,
        "-0.50000#10+0.141#5i",
        Equal,
        Greater,
    );
    test(
        "-7/10+i/10",
        10,
        5,
        Up,
        Down,
        "-0.50000#10+0.133#5i",
        Equal,
        Less,
    );
    test(
        "-7/10+i/10",
        10,
        5,
        Nearest,
        Nearest,
        "-0.50000#10+0.141#5i",
        Equal,
        Greater,
    );
    test("0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
}

#[test]
fn test_log_base_10_1_plus_x_gaussian_rational_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = GaussianRational::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_ref(&x, prec_re, prec_im),
                ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec(x, prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("3/5-4i/7", 1, 1, "0.25#1-0.12#1i", Greater, Greater);
    test(
        "3/5-4i/7",
        1,
        100,
        "0.25#1-0.14897340448542130460007732144157#100i",
        Greater,
        Less,
    );
    test(
        "3/5-4i/7",
        100,
        1,
        "0.23018808382024210380233795171622#100-0.12#1i",
        Greater,
        Greater,
    );
    test(
        "3/5-4i/7",
        20,
        53,
        "0.23018813#20-0.14897340448542132#53i",
        Greater,
        Less,
    );
    test("0", 10, 5, "0.0", Equal, Equal);
    test("1", 10, 5, "0.30127#10", Greater, Equal);
    test("-1", 10, 5, "-Infinity", Equal, Equal);
    test("i", 10, 5, "0.15063#10+0.344#5i", Greater, Greater);
    test("-1+i", 10, 5, "0.688#5i", Equal, Greater);
    test("-1-i", 10, 5, "-0.688#5i", Equal, Less);
    test("-2", 10, 5, "1.38#5i", Equal, Greater);
    test("2", 10, 5, "0.47705#10", Less, Equal);
    test("3/5+4i/5", 10, 5, "0.25244#10+0.203#5i", Less, Greater);
    test("-2/5+4i/5", 10, 5, "0.406#5i", Equal, Greater);
    test("-8/5-4i/5", 10, 5, "-0.969#5i", Equal, Less);
    test("1/3", 10, 5, "0.12488#10", Less, Equal);
    test("-1/3", 10, 5, "-0.17603#10", Greater, Equal);
    test("-4/3", 10, 5, "-0.47705#10+1.38#5i", Greater, Greater);
    test("22/7-i/3", 10, 5, "0.61914#10-0.0352#5i", Greater, Less);
    test(
        "i/10000000000",
        10,
        5,
        "2.1705e-21#10+4.37e-11#5i",
        Less,
        Greater,
    );
    test(
        "1+i/10000000000",
        10,
        5,
        "0.30127#10+2.18e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-i/1267650600228229401496703205376",
        10,
        5,
        "1.3506e-61#10-3.45e-31#5i",
        Less,
        Less,
    );
    test(
        "1+i/1267650600228229401496703205376",
        10,
        5,
        "0.30127#10+1.73e-31#5i",
        Greater,
        Greater,
    );
    test(
        "-1/1267650600228229401496703205376",
        10,
        5,
        "-3.4243e-31#10",
        Greater,
        Equal,
    );
    test(
        "1000000000000000000000000000000-i/3",
        10,
        5,
        "30.000#10-1.42e-31#5i",
        Less,
        Greater,
    );
    test(
        "-1000000000000000000000000000000+i/3",
        10,
        5,
        "30.000#10+1.38#5i",
        Greater,
        Greater,
    );
    test(
        "600000001/1000000000+800000001i/1000000000",
        10,
        5,
        "0.25244#10+0.203#5i",
        Less,
        Greater,
    );
    test("2+i", 10, 5, "0.50000#10+0.141#5i", Equal, Greater);
    test("-999/1000", 10, 5, "-3.0000#10", Equal, Equal);
    test("-7/10+i/10", 10, 5, "-0.50000#10+0.141#5i", Equal, Greater);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_fail_1() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_ref_fail_1() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_fail_2() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_ref_fail_2() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
        Floor,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_fail_3() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_ref_fail_3() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Exact,
        Floor,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_fail_4() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_ref_fail_4() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        5,
        5,
        Floor,
        Exact,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_fail_1() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_ref_fail_1() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        0,
        10,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_fail_2() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec(
        GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_gaussian_rational_prec_ref_fail_2() {
    ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_ref(
        &GaussianRational::from_str("3/5-4i/7").unwrap(),
        10,
        0,
    );
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (GaussianRational, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
        &x, prec_re, prec_im, rm_re, rm_im,
    );
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
            x.clone(),
            prec_re,
            prec_im,
            rm_re,
            rm_im,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.numerator_ref().imaginary != 0u32 {
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
                (&x).conjugate(),
                prec_re,
                prec_im,
                rm_re,
                -rm_im,
            );
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_1_plus_x_gaussian_rational_prec_round_ref(
            &x, 10, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the function of a `ComplexFloat`, if x can be converted to one
    if let Ok(y) = ComplexFloat::try_from(&x) {
        let (z_alt, o_re_alt, o_im_alt) =
            y.log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with `ComplexBigExponentFloat`
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexBigExponentFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, rm_re, rm_im,
        );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&ComplexBigExponentFloat::from(&z))
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_10_1_plus_x_gaussian_rational_prec_round_properties() {
    gaussian_rational_part_precs_and_rms_gen_var_6()
        .test_properties(log_base_10_1_plus_x_gaussian_rational_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_gaussian_rational_prec_helper(
    (x, prec_re, prec_im): (GaussianRational, u64, u64),
) {
    let (z, o_re, o_im) =
        ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_ref(&x, prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec(x.clone(), prec_re, prec_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        ComplexFloat::log_base_10_1_plus_x_gaussian_rational_prec_round_ref(
            &x, prec_re, prec_im, Nearest, Nearest,
        );
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn log_base_10_1_plus_x_gaussian_rational_prec_properties() {
    gaussian_rational_part_precs_gen()
        .test_properties(log_base_10_1_plus_x_gaussian_rational_prec_helper);
}
