// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::conversion::traits::IsGaussianInteger;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_gen, complex_big_exponent_float_part_precs_and_rms_gen_var_9,
    complex_big_exponent_float_part_precs_gen,
    complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1,
    complex_big_exponent_float_part_precs_pair_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_fractional_part_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re: RoundingMode,
                rm_im: RoundingMode,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (z, o_re, o_im) in [
            x.fractional_part_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.fractional_part_prec_round(prec_re, prec_im, rm_re, rm_im),
        ] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test("0.0", 1, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", 1, 20, Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", 1, 20, Down, Up, "0.0", Equal, Equal);
    test("0.0", 1, 20, Up, Down, "0.0", Equal, Equal);
    test("0.0", 1, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("0.0", 20, 2, Floor, Ceiling, "0.0", Equal, Equal);
    test("0.0", 20, 2, Ceiling, Floor, "0.0", Equal, Equal);
    test("0.0", 20, 2, Down, Up, "0.0", Equal, Equal);
    test("0.0", 20, 2, Up, Down, "0.0", Equal, Equal);
    test("0.0", 20, 2, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Ceiling, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Down, Up, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Up, Down, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Floor, Ceiling, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Ceiling, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Down, Up, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Up, Down, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, Nearest, Nearest, "0.0", Equal, Equal);
    test("NaN+2.5i", 1, 20, Floor, Ceiling, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 1, 20, Ceiling, Floor, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 1, 20, Down, Up, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 1, 20, Up, Down, "NaN+0.50i", Equal, Equal);
    test(
        "NaN+2.5i",
        1,
        20,
        Nearest,
        Nearest,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test("NaN+2.5i", 20, 2, Floor, Ceiling, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 20, 2, Ceiling, Floor, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 20, 2, Down, Up, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 20, 2, Up, Down, "NaN+0.50i", Equal, Equal);
    test(
        "NaN+2.5i",
        20,
        2,
        Nearest,
        Nearest,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        Floor,
        Ceiling,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        Ceiling,
        Floor,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test("2.5+NaN*i", 1, 20, Down, Up, "0.50+NaN*i", Equal, Equal);
    test("2.5+NaN*i", 1, 20, Up, Down, "0.50+NaN*i", Equal, Equal);
    test(
        "2.5+NaN*i",
        1,
        20,
        Nearest,
        Nearest,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Floor,
        Ceiling,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        Ceiling,
        Floor,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test("2.5+NaN*i", 20, 2, Down, Up, "0.50+NaN*i", Equal, Equal);
    test("2.5+NaN*i", 20, 2, Up, Down, "0.50+NaN*i", Equal, Equal);
    test(
        "2.5+NaN*i",
        20,
        2,
        Nearest,
        Nearest,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("Infinity-Infinity*i", 1, 20, Down, Up, "0.0", Equal, Equal);
    test("Infinity-Infinity*i", 1, 20, Up, Down, "0.0", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        1,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("Infinity-Infinity*i", 20, 2, Down, Up, "0.0", Equal, Equal);
    test("Infinity-Infinity*i", 20, 2, Up, Down, "0.0", Equal, Equal);
    test(
        "Infinity-Infinity*i",
        20,
        2,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        Floor,
        Ceiling,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        Ceiling,
        Floor,
        "0.75i",
        Equal,
        Equal,
    );
    test("-Infinity+0.75i", 1, 20, Down, Up, "0.75i", Equal, Equal);
    test("-Infinity+0.75i", 1, 20, Up, Down, "0.75i", Equal, Equal);
    test(
        "-Infinity+0.75i",
        1,
        20,
        Nearest,
        Nearest,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        Floor,
        Ceiling,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        Ceiling,
        Floor,
        "0.75i",
        Equal,
        Equal,
    );
    test("-Infinity+0.75i", 20, 2, Down, Up, "0.75i", Equal, Equal);
    test("-Infinity+0.75i", 20, 2, Up, Down, "0.75i", Equal, Equal);
    test(
        "-Infinity+0.75i",
        20,
        2,
        Nearest,
        Nearest,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("2.5-2.5i", 1, 20, Down, Up, "0.50-0.50i", Equal, Equal);
    test("2.5-2.5i", 1, 20, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "2.5-2.5i",
        1,
        20,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("2.5-2.5i", 20, 2, Down, Up, "0.50-0.50i", Equal, Equal);
    test("2.5-2.5i", 20, 2, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "2.5-2.5i",
        20,
        2,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("3.5-3.5i", 1, 20, Down, Up, "0.50-0.50i", Equal, Equal);
    test("3.5-3.5i", 1, 20, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "3.5-3.5i",
        1,
        20,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("3.5-3.5i", 20, 2, Down, Up, "0.50-0.50i", Equal, Equal);
    test("3.5-3.5i", 20, 2, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "3.5-3.5i",
        20,
        2,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("10.5+7.0i", 1, 20, Floor, Ceiling, "0.50", Equal, Equal);
    test("10.5+7.0i", 1, 20, Ceiling, Floor, "0.50", Equal, Equal);
    test("10.5+7.0i", 1, 20, Down, Up, "0.50", Equal, Equal);
    test("10.5+7.0i", 1, 20, Up, Down, "0.50", Equal, Equal);
    test("10.5+7.0i", 1, 20, Nearest, Nearest, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, Floor, Ceiling, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, Ceiling, Floor, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, Down, Up, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, Up, Down, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, Nearest, Nearest, "0.50", Equal, Equal);
    test(
        "-0.3+0.3i",
        1,
        20,
        Floor,
        Ceiling,
        "-0.50+0.31i",
        Less,
        Equal,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        Ceiling,
        Floor,
        "-0.25+0.31i",
        Greater,
        Equal,
    );
    test("-0.3+0.3i", 1, 20, Down, Up, "-0.25+0.31i", Greater, Equal);
    test("-0.3+0.3i", 1, 20, Up, Down, "-0.50+0.31i", Less, Equal);
    test(
        "-0.3+0.3i",
        1,
        20,
        Nearest,
        Nearest,
        "-0.25+0.31i",
        Greater,
        Equal,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        Floor,
        Ceiling,
        "-0.31+0.38i",
        Equal,
        Greater,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        Ceiling,
        Floor,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test("-0.3+0.3i", 20, 2, Down, Up, "-0.31+0.38i", Equal, Greater);
    test("-0.3+0.3i", 20, 2, Up, Down, "-0.31+0.25i", Equal, Less);
    test(
        "-0.3+0.3i",
        20,
        2,
        Nearest,
        Nearest,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("0.5-0.5i", 1, 20, Down, Up, "0.50-0.50i", Equal, Equal);
    test("0.5-0.5i", 1, 20, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "0.5-0.5i",
        1,
        20,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        Floor,
        Ceiling,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test("0.5-0.5i", 20, 2, Down, Up, "0.50-0.50i", Equal, Equal);
    test("0.5-0.5i", 20, 2, Up, Down, "0.50-0.50i", Equal, Equal);
    test(
        "0.5-0.5i",
        20,
        2,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Floor,
        Ceiling,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Ceiling,
        Floor,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Down,
        Up,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Up,
        Down,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        Nearest,
        Nearest,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Floor,
        Ceiling,
        "1.2e-30i",
        Equal,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Ceiling,
        Floor,
        "7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Down,
        Up,
        "1.2e-30i",
        Equal,
        Greater,
    );
    test("1.0e30+1.0e-30i", 20, 2, Up, Down, "7.9e-31i", Equal, Less);
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        Nearest,
        Nearest,
        "1.2e-30i",
        Equal,
        Greater,
    );
    test("3.0-4.0i", 1, 20, Floor, Ceiling, "0.0", Equal, Equal);
    test("3.0-4.0i", 1, 20, Ceiling, Floor, "0.0", Equal, Equal);
    test("3.0-4.0i", 1, 20, Down, Up, "0.0", Equal, Equal);
    test("3.0-4.0i", 1, 20, Up, Down, "0.0", Equal, Equal);
    test("3.0-4.0i", 1, 20, Nearest, Nearest, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, Floor, Ceiling, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, Ceiling, Floor, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, Down, Up, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, Up, Down, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, Nearest, Nearest, "0.0", Equal, Equal);
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Floor,
        Ceiling,
        "-1.0+1.0i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Ceiling,
        Floor,
        "-0.50+0.99999905i",
        Greater,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Down,
        Up,
        "-0.50+1.0i",
        Greater,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Up,
        Down,
        "-1.0+0.99999905i",
        Less,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        Nearest,
        Nearest,
        "-1.0+1.0i",
        Less,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Floor,
        Ceiling,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Ceiling,
        Floor,
        "-0.75+0.75i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Down,
        Up,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Up,
        Down,
        "-0.75+0.75i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        Nearest,
        Nearest,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Floor,
        Ceiling,
        "0.25-0.71828175i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Ceiling,
        Floor,
        "0.50-0.7182827i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Down,
        Up,
        "0.25-0.7182827i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Up,
        Down,
        "0.50-0.71828175i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        Nearest,
        Nearest,
        "0.25-0.71828175i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Floor,
        Ceiling,
        "0.3333330-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Ceiling,
        Floor,
        "0.33333349-0.75i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Down,
        Up,
        "0.3333330-0.75i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Up,
        Down,
        "0.33333349-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        Nearest,
        Nearest,
        "0.33333349-0.75i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn fractional_part_prec_round_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round_ref(0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round_ref(5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn fractional_part_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
fn fractional_part_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_9().test_properties(
        |(x, prec_re, prec_im, rm_re, rm_im)| {
            let (z, o_re, o_im) = x.fractional_part_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
            assert!(z.is_valid());
            let (z_alt, o_re_alt, o_im_alt) = x
                .clone()
                .fractional_part_prec_round(prec_re, prec_im, rm_re, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&z_alt),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
            // - each part is the result for that part
            let (real, o_re_alt) = x.real.fractional_part_prec_round_ref(prec_re, rm_re);
            let (imaginary, o_im_alt) = x.imaginary.fractional_part_prec_round_ref(prec_im, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat { real, imaginary })
                ),
                ComparableComplexBigExponentFloatRef(&z)
            );
            assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        },
    );
}

#[test]
fn test_fractional_part_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            for (z, o_re, o_im) in [
                x.fractional_part_prec_ref(prec_re, prec_im),
                x.fractional_part_prec(prec_re, prec_im),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.0", 1, 20, "0.0", Equal, Equal);
    test("0.0", 20, 2, "0.0", Equal, Equal);
    test("-0.0-0.0i", 1, 20, "0.0", Equal, Equal);
    test("-0.0-0.0i", 20, 2, "0.0", Equal, Equal);
    test("NaN+2.5i", 1, 20, "NaN+0.50i", Equal, Equal);
    test("NaN+2.5i", 20, 2, "NaN+0.50i", Equal, Equal);
    test("2.5+NaN*i", 1, 20, "0.50+NaN*i", Equal, Equal);
    test("2.5+NaN*i", 20, 2, "0.50+NaN*i", Equal, Equal);
    test("Infinity-Infinity*i", 1, 20, "0.0", Equal, Equal);
    test("Infinity-Infinity*i", 20, 2, "0.0", Equal, Equal);
    test("-Infinity+0.75i", 1, 20, "0.75i", Equal, Equal);
    test("-Infinity+0.75i", 20, 2, "0.75i", Equal, Equal);
    test("2.5-2.5i", 1, 20, "0.50-0.50i", Equal, Equal);
    test("2.5-2.5i", 20, 2, "0.50-0.50i", Equal, Equal);
    test("3.5-3.5i", 1, 20, "0.50-0.50i", Equal, Equal);
    test("3.5-3.5i", 20, 2, "0.50-0.50i", Equal, Equal);
    test("10.5+7.0i", 1, 20, "0.50", Equal, Equal);
    test("10.5+7.0i", 20, 2, "0.50", Equal, Equal);
    test("-0.3+0.3i", 1, 20, "-0.25+0.31i", Greater, Equal);
    test("-0.3+0.3i", 20, 2, "-0.31+0.25i", Equal, Less);
    test("0.5-0.5i", 1, 20, "0.50-0.50i", Equal, Equal);
    test("0.5-0.5i", 20, 2, "0.50-0.50i", Equal, Equal);
    test("1.0e30+1.0e-30i", 1, 20, "9.984e-31i", Equal, Equal);
    test("1.0e30+1.0e-30i", 20, 2, "1.2e-30i", Equal, Greater);
    test("3.0-4.0i", 1, 20, "0.0", Equal, Equal);
    test("3.0-4.0i", 20, 2, "0.0", Equal, Equal);
    test("-1000000.75+0.99999999i", 1, 20, "-1.0+1.0i", Less, Greater);
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        "0.25-0.71828175i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        "0.33333349-0.75i",
        Greater,
        Less,
    );
}

#[test]
#[should_panic]
fn fractional_part_prec_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec(0, 5);
}

#[test]
#[should_panic]
fn fractional_part_prec_ref_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_ref(0, 5);
}

#[test]
#[should_panic]
fn fractional_part_prec_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec(5, 0);
}

#[test]
#[should_panic]
fn fractional_part_prec_ref_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .fractional_part_prec_ref(5, 0);
}

#[test]
fn fractional_part_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(|(x, prec_re, prec_im)| {
        let (z, o_re, o_im) = x.fractional_part_prec_ref(prec_re, prec_im);
        assert!(z.is_valid());
        let (z_alt, o_re_alt, o_im_alt) = x.clone().fractional_part_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
        // - each part is the result for that part
        let (real, o_re_alt) = x.real.fractional_part_prec_ref(prec_re);
        let (imaginary, o_im_alt) = x.imaginary.fractional_part_prec_ref(prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&(ComplexBigExponentFloat { real, imaginary })),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!((o_re_alt, o_im_alt), (o_re, o_im));
    });
}

#[test]
fn test_fractional_part() {
    let test = |s, out: &str| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for z in [x.fractional_part_ref(), x.fractional_part()] {
            assert!(z.is_valid());
            assert_eq!(z.to_string(), out);
        }
    };
    test("0.0", "0.0");
    test("-0.0-0.0i", "0.0");
    test("NaN+2.5i", "NaN+0.50i");
    test("2.5+NaN*i", "0.50+NaN*i");
    test("Infinity-Infinity*i", "0.0");
    test("-Infinity+0.75i", "0.75i");
    test("2.5-2.5i", "0.50-0.50i");
    test("3.5-3.5i", "0.50-0.50i");
    test("10.5+7.0i", "0.50");
    test("-0.3+0.3i", "-0.31+0.31i");
    test("0.5-0.5i", "0.50-0.50i");
    test("1.0e30+1.0e-30i", "9.984e-31i");
    test("3.0-4.0i", "0.0");
    test("-1000000.75+0.99999999i", "-0.75+0.9999999925i");
    test("0.33333333-2.7182818i", "0.333333328-0.718281806i");
}

#[test]
fn fractional_part_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let z = x.fractional_part_ref();
        assert!(z.is_valid());
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&x.clone().fractional_part()),
            ComparableComplexBigExponentFloatRef(&z)
        );
        // - each part is the result for that part
        assert_eq!(
            ComparableComplexBigExponentFloatRef(
                &(ComplexBigExponentFloat {
                    real: x.real.fractional_part_ref(),
                    imaginary: x.imaginary.fractional_part_ref()
                })
            ),
            ComparableComplexBigExponentFloatRef(&z)
        );
        // - taking the fractional part again changes nothing
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z.fractional_part_ref()),
            ComparableComplexBigExponentFloatRef(&z)
        );
    });
}

#[test]
fn test_integer_and_fractional_parts_prec_round() {
    let test = |s,
                iprec_re: u64,
                iprec_im: u64,
                fprec_re: u64,
                fprec_im: u64,
                rm_re: RoundingMode,
                rm_im: RoundingMode,
                i_out: &str,
                io_re_out: Ordering,
                io_im_out: Ordering,
                f_out: &str,
                fo_re_out: Ordering,
                fo_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for ((i, io_re, io_im), (f, fo_re, fo_im)) in [
            x.integer_and_fractional_parts_prec_round_ref(
                iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
            ),
            x.integer_and_fractional_parts_prec_round(
                iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
            ),
        ] {
            assert!(i.is_valid());
            assert_eq!(i.to_string(), i_out);
            assert_eq!(io_re, io_re_out);
            assert_eq!(io_im, io_im_out);
            assert!(f.is_valid());
            assert_eq!(f.to_string(), f_out);
            assert_eq!(fo_re, fo_re_out);
            assert_eq!(fo_im, fo_im_out);
        }
    };
    test(
        "0.0", 1, 20, 20, 1, Floor, Ceiling, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 1, 20, 20, 1, Ceiling, Floor, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 1, 20, 20, 1, Down, Up, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 1, 20, 20, 1, Up, Down, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 1, 20, 20, 1, Nearest, Nearest, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, Floor, Ceiling, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, Ceiling, Floor, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, Down, Up, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, Up, Down, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, Nearest, Nearest, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
        "1.0i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "-Infinity",
        Equal,
        Equal,
        "0.50i",
        Equal,
        Less,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "-Infinity",
        Equal,
        Equal,
        "1.0i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "-Infinity",
        Equal,
        Equal,
        "0.50i",
        Equal,
        Less,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
        "1.0i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "2.0-3.0i",
        Less,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "4.0-3.0i",
        Greater,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "2.0-3.0i",
        Less,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "4.0-3.0i",
        Greater,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "4.0-3.0i",
        Greater,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "8.0+7.0i",
        Less,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "16.0+7.0i",
        Greater,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "8.0+7.0i",
        Less,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "16.0+7.0i",
        Greater,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "8.0+7.0i",
        Less,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "10.0+8.0i",
        Equal,
        Greater,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "10.0+6.0i",
        Equal,
        Less,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "10.0+8.0i",
        Equal,
        Greater,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "10.0+6.0i",
        Equal,
        Less,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "10.0+8.0i",
        Equal,
        Greater,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.50i",
        Equal,
        Greater,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.50i",
        Equal,
        Greater,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "6.3e29",
        Less,
        Equal,
        "1.6e-30i",
        Equal,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "1.3e30",
        Greater,
        Equal,
        "7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "6.3e29",
        Less,
        Equal,
        "1.6e-30i",
        Equal,
        Greater,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "1.3e30",
        Greater,
        Equal,
        "7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "1.3e30",
        Greater,
        Equal,
        "7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, Floor, Ceiling, "2.0-4.0i", Less, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, Ceiling, Floor, "4.0-4.0i", Greater, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, Down, Up, "2.0-4.0i", Less, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, Up, Down, "4.0-4.0i", Greater, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, Nearest, Nearest, "4.0-4.0i", Greater, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, Floor, Ceiling, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, Ceiling, Floor, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, Down, Up, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, Up, Down, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, Nearest, Nearest, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "-1.0e6",
        Less,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "-5.2e5",
        Greater,
        Equal,
        "-0.75+0.50i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "-5.2e5",
        Greater,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "-1.0e6",
        Less,
        Equal,
        "-0.75+0.50i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "-1.0e6",
        Less,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+0.99999905i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+0.99999905i",
        Equal,
        Less,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        Floor,
        Ceiling,
        "-2.0i",
        Equal,
        Equal,
        "0.3333330-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        Ceiling,
        Floor,
        "-2.0i",
        Equal,
        Equal,
        "0.33333349-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        Down,
        Up,
        "-2.0i",
        Equal,
        Equal,
        "0.3333330-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        Up,
        Down,
        "-2.0i",
        Equal,
        Equal,
        "0.33333349-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        Nearest,
        Nearest,
        "-2.0i",
        Equal,
        Equal,
        "0.33333349-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        Floor,
        Ceiling,
        "-2.0i",
        Equal,
        Equal,
        "0.31-0.71828175i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        Ceiling,
        Floor,
        "-2.0i",
        Equal,
        Equal,
        "0.38-0.7182827i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        Down,
        Up,
        "-2.0i",
        Equal,
        Equal,
        "0.31-0.7182827i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        Up,
        Down,
        "-2.0i",
        Equal,
        Equal,
        "0.38-0.71828175i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        Nearest,
        Nearest,
        "-2.0i",
        Equal,
        Equal,
        "0.31-0.71828175i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(0, 5, 5, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(0, 5, 5, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(5, 0, 5, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(5, 0, 5, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(5, 5, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(5, 5, 0, 5, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(5, 5, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(5, 5, 5, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_5() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(5, 5, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_5() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(5, 5, 5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_fail_6() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round(5, 5, 5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_round_ref_fail_6() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_round_ref(5, 5, 5, 5, Floor, Exact);
}

#[test]
fn integer_and_fractional_parts_prec_round_properties() {
    complex_big_exponent_float_part_precs_pair_and_rms_gen_var_1().test_properties(
        |(x, iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im)| {
            let ((i, io_re, io_im), (f, fo_re, fo_im)) = x
                .integer_and_fractional_parts_prec_round_ref(
                    iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
                );
            assert!(i.is_valid());
            assert!(f.is_valid());
            let ((i_alt, io_re_alt, io_im_alt), (f_alt, fo_re_alt, fo_im_alt)) =
                x.clone().integer_and_fractional_parts_prec_round(
                    iprec_re, iprec_im, fprec_re, fprec_im, rm_re, rm_im,
                );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&i_alt),
                ComparableComplexBigExponentFloatRef(&i)
            );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&f_alt),
                ComparableComplexBigExponentFloatRef(&f)
            );
            assert_eq!((io_re_alt, io_im_alt), (io_re, io_im));
            assert_eq!((fo_re_alt, fo_im_alt), (fo_re, fo_im));
            // - each part is the result for that part
            let ((ir, io_re_alt), (fr, fo_re_alt)) = x
                .real
                .integer_and_fractional_parts_prec_round_ref(iprec_re, fprec_re, rm_re);
            let ((ii, io_im_alt), (fi, fo_im_alt)) = x
                .imaginary
                .integer_and_fractional_parts_prec_round_ref(iprec_im, fprec_im, rm_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat {
                        real: ir,
                        imaginary: ii
                    })
                ),
                ComparableComplexBigExponentFloatRef(&i)
            );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat {
                        real: fr,
                        imaginary: fi
                    })
                ),
                ComparableComplexBigExponentFloatRef(&f)
            );
            assert_eq!((io_re_alt, io_im_alt), (io_re, io_im));
            assert_eq!((fo_re_alt, fo_im_alt), (fo_re, fo_im));
            if x.real.is_finite() && x.imaginary.is_finite() {
                assert!(i.is_gaussian_integer());
            }
        },
    );
}

#[test]
fn test_integer_and_fractional_parts_prec() {
    let test = |s,
                iprec_re: u64,
                iprec_im: u64,
                fprec_re: u64,
                fprec_im: u64,
                i_out: &str,
                io_re_out: Ordering,
                io_im_out: Ordering,
                f_out: &str,
                fo_re_out: Ordering,
                fo_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for ((i, io_re, io_im), (f, fo_re, fo_im)) in [
            x.integer_and_fractional_parts_prec_ref(iprec_re, iprec_im, fprec_re, fprec_im),
            x.integer_and_fractional_parts_prec(iprec_re, iprec_im, fprec_re, fprec_im),
        ] {
            assert!(i.is_valid());
            assert_eq!(i.to_string(), i_out);
            assert_eq!(io_re, io_re_out);
            assert_eq!(io_im, io_im_out);
            assert!(f.is_valid());
            assert_eq!(f.to_string(), f_out);
            assert_eq!(fo_re, fo_re_out);
            assert_eq!(fo_im, fo_im_out);
        }
    };
    test(
        "0.0", 1, 20, 20, 1, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "0.0", 20, 2, 3, 20, "0.0", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "-0.0-0.0i",
        1,
        20,
        20,
        1,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        20,
        2,
        3,
        20,
        "0.0",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        1,
        20,
        20,
        1,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "NaN+2.5i",
        20,
        2,
        3,
        20,
        "NaN+2.0i",
        Equal,
        Equal,
        "NaN+0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        1,
        20,
        20,
        1,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "2.5+NaN*i",
        20,
        2,
        3,
        20,
        "2.0+NaN*i",
        Equal,
        Equal,
        "0.50+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        1,
        20,
        20,
        1,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "Infinity-Infinity*i",
        20,
        2,
        3,
        20,
        "Infinity-Infinity*i",
        Equal,
        Equal,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.75i",
        1,
        20,
        20,
        1,
        "-Infinity",
        Equal,
        Equal,
        "1.0i",
        Equal,
        Greater,
    );
    test(
        "-Infinity+0.75i",
        20,
        2,
        3,
        20,
        "-Infinity",
        Equal,
        Equal,
        "0.75i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        1,
        20,
        20,
        1,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "2.5-2.5i",
        20,
        2,
        3,
        20,
        "2.0-2.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        1,
        20,
        20,
        1,
        "4.0-3.0i",
        Greater,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "3.5-3.5i",
        20,
        2,
        3,
        20,
        "3.0-3.0i",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        1,
        20,
        20,
        1,
        "8.0+7.0i",
        Less,
        Equal,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "10.5+7.0i",
        20,
        2,
        3,
        20,
        "10.0+8.0i",
        Equal,
        Greater,
        "0.50",
        Equal,
        Equal,
    );
    test(
        "-0.3+0.3i",
        1,
        20,
        20,
        1,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.25i",
        Equal,
        Less,
    );
    test(
        "-0.3+0.3i",
        20,
        2,
        3,
        20,
        "0.0",
        Equal,
        Equal,
        "-0.31+0.31i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        1,
        20,
        20,
        1,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "0.5-0.5i",
        20,
        2,
        3,
        20,
        "0.0",
        Equal,
        Equal,
        "0.50-0.50i",
        Equal,
        Equal,
    );
    test(
        "1.0e30+1.0e-30i",
        1,
        20,
        20,
        1,
        "1.3e30",
        Greater,
        Equal,
        "7.9e-31i",
        Equal,
        Less,
    );
    test(
        "1.0e30+1.0e-30i",
        20,
        2,
        3,
        20,
        "1.000e30",
        Equal,
        Equal,
        "9.984e-31i",
        Equal,
        Equal,
    );
    test(
        "3.0-4.0i", 1, 20, 20, 1, "4.0-4.0i", Greater, Equal, "0.0", Equal, Equal,
    );
    test(
        "3.0-4.0i", 20, 2, 3, 20, "3.0-4.0i", Equal, Equal, "0.0", Equal, Equal,
    );
    test(
        "-1000000.75+0.99999999i",
        1,
        20,
        20,
        1,
        "-1.0e6",
        Less,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "-1000000.75+0.99999999i",
        20,
        2,
        3,
        20,
        "-1.00000e6",
        Equal,
        Equal,
        "-0.75+1.0i",
        Equal,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        20,
        20,
        1,
        "-2.0i",
        Equal,
        Equal,
        "0.33333349-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        2,
        3,
        20,
        "-2.0i",
        Equal,
        Equal,
        "0.31-0.71828175i",
        Less,
        Greater,
    );
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec(0, 5, 5, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_ref_fail_1() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_ref(0, 5, 5, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec(5, 0, 5, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_ref_fail_2() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_ref(5, 0, 5, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec(5, 5, 0, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_ref_fail_3() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_ref(5, 5, 0, 5);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec(5, 5, 5, 0);
}

#[test]
#[should_panic]
fn integer_and_fractional_parts_prec_ref_fail_4() {
    ComplexBigExponentFloat::from_str("0.33333333-2.7182818i")
        .unwrap()
        .integer_and_fractional_parts_prec_ref(5, 5, 5, 0);
}

#[test]
fn integer_and_fractional_parts_prec_properties() {
    complex_big_exponent_float_part_precs_pair_gen().test_properties(
        |(x, iprec_re, iprec_im, fprec_re, fprec_im)| {
            let ((i, io_re, io_im), (f, fo_re, fo_im)) =
                x.integer_and_fractional_parts_prec_ref(iprec_re, iprec_im, fprec_re, fprec_im);
            assert!(i.is_valid());
            assert!(f.is_valid());
            let ((i_alt, io_re_alt, io_im_alt), (f_alt, fo_re_alt, fo_im_alt)) = x
                .clone()
                .integer_and_fractional_parts_prec(iprec_re, iprec_im, fprec_re, fprec_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&i_alt),
                ComparableComplexBigExponentFloatRef(&i)
            );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(&f_alt),
                ComparableComplexBigExponentFloatRef(&f)
            );
            assert_eq!((io_re_alt, io_im_alt), (io_re, io_im));
            assert_eq!((fo_re_alt, fo_im_alt), (fo_re, fo_im));
            // - each part is the result for that part
            let ((ir, io_re_alt), (fr, fo_re_alt)) = x
                .real
                .integer_and_fractional_parts_prec_ref(iprec_re, fprec_re);
            let ((ii, io_im_alt), (fi, fo_im_alt)) = x
                .imaginary
                .integer_and_fractional_parts_prec_ref(iprec_im, fprec_im);
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat {
                        real: ir,
                        imaginary: ii
                    })
                ),
                ComparableComplexBigExponentFloatRef(&i)
            );
            assert_eq!(
                ComparableComplexBigExponentFloatRef(
                    &(ComplexBigExponentFloat {
                        real: fr,
                        imaginary: fi
                    })
                ),
                ComparableComplexBigExponentFloatRef(&f)
            );
            assert_eq!((io_re_alt, io_im_alt), (io_re, io_im));
            assert_eq!((fo_re_alt, fo_im_alt), (fo_re, fo_im));
            if x.real.is_finite() && x.imaginary.is_finite() {
                assert!(i.is_gaussian_integer());
            }
        },
    );
}

#[test]
fn test_integer_and_fractional_parts() {
    let test = |s, i_out: &str, f_out: &str| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for (i, f) in [x.integer_and_fractional_parts_ref(), x.integer_and_fractional_parts()] {
            assert!(i.is_valid());
            assert_eq!(i.to_string(), i_out);
            assert!(f.is_valid());
            assert_eq!(f.to_string(), f_out);
        }
    };
    test("0.0", "0.0", "0.0");
    test("-0.0-0.0i", "0.0", "0.0");
    test("NaN+2.5i", "NaN+2.0i", "NaN+0.50i");
    test("2.5+NaN*i", "2.0+NaN*i", "0.50+NaN*i");
    test("Infinity-Infinity*i", "Infinity-Infinity*i", "0.0");
    test("-Infinity+0.75i", "-Infinity", "0.75i");
    test("2.5-2.5i", "2.0-2.0i", "0.50-0.50i");
    test("3.5-3.5i", "3.0-3.0i", "0.50-0.50i");
    test("10.5+7.0i", "10.0+7.0i", "0.50");
    test("-0.3+0.3i", "0.0", "-0.31+0.31i");
    test("0.5-0.5i", "0.0", "0.50-0.50i");
    test("1.0e30+1.0e-30i", "1.000e30", "9.984e-31i");
    test("3.0-4.0i", "3.0-4.0i", "0.0");
    test(
        "-1000000.75+0.99999999i",
        "-1.00000e6",
        "-0.75+0.9999999925i",
    );
    test("0.33333333-2.7182818i", "-2.0i", "0.333333328-0.718281806i");
}

#[test]
fn integer_and_fractional_parts_properties() {
    complex_big_exponent_float_gen().test_properties(|x| {
        let (i, f) = x.integer_and_fractional_parts_ref();
        assert!(i.is_valid());
        assert!(f.is_valid());
        let (i_alt, f_alt) = x.clone().integer_and_fractional_parts();
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&i_alt),
            ComparableComplexBigExponentFloatRef(&i)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&f_alt),
            ComparableComplexBigExponentFloatRef(&f)
        );
        // - each part is the result for that part
        let (ir, fr) = x.real.integer_and_fractional_parts_ref();
        let (ii, fi) = x.imaginary.integer_and_fractional_parts_ref();
        assert_eq!(
            ComparableComplexBigExponentFloatRef(
                &(ComplexBigExponentFloat {
                    real: ir,
                    imaginary: ii
                })
            ),
            ComparableComplexBigExponentFloatRef(&i)
        );
        assert_eq!(
            ComparableComplexBigExponentFloatRef(
                &(ComplexBigExponentFloat {
                    real: fr,
                    imaginary: fi
                })
            ),
            ComparableComplexBigExponentFloatRef(&f)
        );
        if x.real.is_finite() && x.imaginary.is_finite() {
            assert!(i.is_gaussian_integer());
            // - the results add up to the input
            assert_eq!(&i + &f, x);
        }
    });
}
