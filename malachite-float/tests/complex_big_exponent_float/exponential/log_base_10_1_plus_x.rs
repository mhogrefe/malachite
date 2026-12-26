// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::big_exponent_float::ComparableBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_part_precs_and_rms_gen_var_11,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_log_base_10_1_plus_x_prec_round() {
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
            z_alt.log_base_10_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            x.log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im),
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
        "0.25-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.50-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.25-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.50-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.50-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.25-0.4841396690673063257899977451705i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.50-0.48413966906730632578999774517089i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.25-0.48413966906730632578999774517089i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.50-0.4841396690673063257899977451705i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.50-0.48413966906730632578999774517089i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.4811096772541907502945541103266-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.48110967725419075029455411032698-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.4811096772541907502945541103266-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.48110967725419075029455411032698-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.4811096772541907502945541103266-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.481110-0.4841396690673063i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.48111010-0.48413966906730638i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.481110-0.48413966906730638i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.48111010-0.4841396690673063i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.481110-0.4841396690673063i",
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
        "Infinity+0.656i",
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
        "Infinity+0.328i",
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
        "Infinity+1.31i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.31i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.31i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.06i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.30127", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.30127", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity",
        Equal,
        Equal,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063+0.328i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063-0.344i",
        Greater,
        Less,
    );
    test("-1.0+1.0i", 10, 5, Nearest, Floor, "0.656i", Equal, Less);
    test("-1.0-1.0i", 10, 5, Nearest, Floor, "-0.688i", Equal, Less);
    test("-2.0", 10, 5, Nearest, Floor, "1.31i", Equal, Less);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "1.31i", Equal, Less);
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.30127+1.31i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.15063+1.0i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.47705", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.19897-0.141i",
        Greater,
        Less,
    );
    test(
        "1.0e30-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "30.0-4.44e-31i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "4.3372e-31-4.44e-31i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.30127", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.75293+0.328i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.25928+0.195i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.002739+0.406i",
        Less,
        Less,
    );
    test(
        "2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.133i",
        Equal,
        Less,
    );
    test("99.0", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("5.0+8.0i", 10, 5, Nearest, Floor, "1.0+0.391i", Equal, Less);
    test(
        "-2.0+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.812i",
        Equal,
        Less,
    );
    test(
        "17.0+26.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5+0.406i",
        Equal,
        Less,
    );
    test("0.0", 1, 1, Exact, Exact, "0.0", Equal, Equal);
    test("-1.0", 1, 1, Exact, Exact, "-Infinity", Equal, Equal);
    test("Infinity", 1, 1, Exact, Exact, "Infinity", Equal, Equal);
    test("NaN", 1, 1, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("999.0", 2, 1, Exact, Exact, "3.0", Equal, Equal);
}

#[test]
fn test_log_base_10_1_plus_x_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_alt = x.clone();
            let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.log_base_10_1_plus_x_prec_ref(prec_re, prec_im),
                x.log_base_10_1_plus_x_prec(prec_re, prec_im),
                (z_alt, o_re_alt, o_im_alt),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.50-0.50i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.50-0.48413966906730632578999774517089i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.4811096772541907502945541103266-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.481110-0.4841396690673063i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+0.688i", Equal, Greater);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+0.344i",
        Equal,
        Greater,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+1.38i", Equal, Greater);
    test("-Infinity-0.0i", 10, 5, "Infinity+1.38i", Equal, Greater);
    test("-Infinity+1.0i", 10, 5, "Infinity+1.38i", Equal, Greater);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-1.0i",
        Equal,
        Greater,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.30127", Greater, Equal);
    test("1.0-0.0i", 10, 5, "0.30127", Greater, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0i", 10, 5, "0.15063+0.344i", Greater, Greater);
    test("-1.0i", 10, 5, "0.15063-0.344i", Greater, Less);
    test("-1.0+1.0i", 10, 5, "0.688i", Equal, Greater);
    test("-1.0-1.0i", 10, 5, "-0.688i", Equal, Less);
    test("-2.0", 10, 5, "1.38i", Equal, Greater);
    test("-2.0-0.0i", 10, 5, "1.38i", Equal, Greater);
    test("-3.0-0.0i", 10, 5, "0.30127+1.38i", Greater, Greater);
    test("-2.0+1.0i", 10, 5, "0.15063+1.0i", Greater, Less);
    test("2.0", 10, 5, "0.47705", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.19897-0.141i", Greater, Less);
    test("1.0e30-1.0i", 10, 5, "30.0-4.44e-31i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "4.3372e-31-4.44e-31i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, "-0.30127", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.75293+0.344i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.25928+0.203i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "0.002739+0.406i", Less, Less);
    test("2.0+1.0i", 10, 5, "0.50+0.141i", Equal, Greater);
    test("99.0", 10, 5, "2.0", Equal, Equal);
    test("5.0+8.0i", 10, 5, "1.0+0.406i", Equal, Greater);
    test("-2.0+3.0i", 10, 5, "0.50+0.812i", Equal, Less);
    test("17.0+26.0i", 10, 5, "1.5+0.422i", Equal, Greater);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec(10, 0);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn log_base_10_1_plus_x_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.log_base_10_1_plus_x_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x
        .clone()
        .log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) =
        z_alt.log_base_10_1_plus_x_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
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
            .log_base_10_1_plus_x_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with `log_base_1_plus_x`
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_1_plus_x_prec_round_ref(10, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the logarithm of a `BigExponentFloat`, if the input is real and has a real
    //   logarithm
    if x.imaginary == 0u32 && x.real > -1i32 {
        let (real, o) = x.real.log_base_10_1_plus_x_prec_round_ref(prec_re, rm_re);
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
                ComplexBigExponentFloat::log_base_10_1_plus_x_gaussian_rational_prec_round(
                    q, prec_re, prec_im, rm_re, rm_im,
                );
            assert_eq!(z_alt, z);
            assert_eq!(o_re_alt, o_re);
            assert_eq!(o_im_alt, o_im);
        }
        // - agrees with the logarithm of 1 + x
        let (z_alt, o_re_alt, o_im_alt) = (&x + ComplexBigExponentFloat::ONE)
            .log_base_10_prec_round(prec_re, prec_im, rm_re, rm_im);
        assert_eq!(z_alt, z);
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn log_base_10_1_plus_x_prec_round_properties() {
    complex_big_exponent_float_part_precs_and_rms_gen_var_11()
        .test_properties(log_base_10_1_plus_x_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn log_base_10_1_plus_x_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let (z_alt, o_re_alt, o_im_alt) = x.clone().log_base_10_1_plus_x_prec(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let mut z_alt = x.clone();
    let (o_re_alt, o_im_alt) = z_alt.log_base_10_1_plus_x_prec_assign(prec_re, prec_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    let (z_alt, o_re_alt, o_im_alt) =
        x.log_base_10_1_plus_x_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - the result for the conjugate is the conjugate of the result
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        let (z_alt, o_re_alt, o_im_alt) =
            (&x).conjugate().log_base_10_1_plus_x_prec(prec_re, prec_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn log_base_10_1_plus_x_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(log_base_10_1_plus_x_prec_helper);
}

// Inputs for which the result is rational or extremely close to a number with few bits, and other
// values that need care.
#[test]
fn log_base_10_1_plus_x_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.log_base_10_1_plus_x_prec_round(5, 10, rm_re, rm_im);
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "9.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+b.2E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+b.1cE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+b.2E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+b.1cE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "9.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+b.2E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "-b.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-1.5di",
        Less,
        Greater,
    );
    test(
        "-b.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-1.5d8i",
        Greater,
        Less,
    );
    test(
        "-b.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-1.5d8i",
        Less,
        Less,
    );
    test(
        "-b.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-1.5di",
        Greater,
        Greater,
    );
    test(
        "-b.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-1.5d8i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.cE-10000000000000000000001+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.0E-10000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.cE-10000000000000000000001+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.0E-10000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.0E-10000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.6E-20000000000000000000001+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.8E-20000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.6E-20000000000000000000001+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.8E-20000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.8E-20000000000000000000001+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "d.8E-40000000000000000000002+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "e.0E-40000000000000000000002+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Down,
        Up,
        "d.8E-40000000000000000000002+6.f4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Up,
        Down,
        "e.0E-40000000000000000000002+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-8.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "e.0E-40000000000000000000002+6.f2E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.4c+3.7aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.5+3.79E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.4c+3.7aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.5+3.79E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.4c+3.79E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-2.aE+18+0.aeci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.8E+18+0.ae8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-2.8E+18+0.aeci",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-2.aE+18+0.ae8i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.8E+18+0.aeci",
        Greater,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.6E-20000000000000000000001+1.5d8i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.8E-20000000000000000000001+1.5di",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.6E-20000000000000000000001+1.5d8i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.8E-20000000000000000000001+1.5di",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.8E-20000000000000000000001+1.5d8i",
        Greater,
        Greater,
    );
    test("-1.0+a.0i", Floor, Ceiling, "1.0+0.aeci", Equal, Greater);
    test("-1.0+a.0i", Ceiling, Floor, "1.0+0.ae8i", Equal, Less);
    test("-1.0+a.0i", Down, Up, "1.0+0.aeci", Equal, Greater);
    test("-1.0+a.0i", Up, Down, "1.0+0.ae8i", Equal, Less);
    test("-1.0+a.0i", Nearest, Nearest, "1.0+0.aeci", Equal, Greater);
    test("2.0+1.0i", Floor, Ceiling, "0.8+0.23di", Equal, Greater);
    test("2.0+1.0i", Ceiling, Floor, "0.8+0.23ci", Equal, Less);
    test("2.0+1.0i", Down, Up, "0.8+0.23di", Equal, Greater);
    test("2.0+1.0i", Up, Down, "0.8+0.23ci", Equal, Less);
    test("2.0+1.0i", Nearest, Nearest, "0.8+0.23ci", Equal, Less);
    test("1.0+1.0i", Floor, Ceiling, "0.58+0.339i", Less, Greater);
    test("1.0+1.0i", Ceiling, Floor, "0.5c+0.338i", Greater, Less);
    test("1.0+1.0i", Down, Up, "0.58+0.339i", Less, Greater);
    test("1.0+1.0i", Up, Down, "0.5c+0.338i", Greater, Less);
    test("1.0+1.0i", Nearest, Nearest, "0.58+0.339i", Less, Greater);
    test(
        "1.0E-10000000000000000000000+3.0i",
        Floor,
        Ceiling,
        "0.8+0.8bi",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        Ceiling,
        Floor,
        "0.88+0.8aci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        Down,
        Up,
        "0.8+0.8bi",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        Up,
        Down,
        "0.88+0.8aci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+3.0i",
        Nearest,
        Nearest,
        "0.8+0.8aci",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-3.0i",
        Floor,
        Ceiling,
        "0.7c-0.8aci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-3.0i",
        Ceiling,
        Floor,
        "0.8-0.8bi",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-3.0i",
        Down,
        Up,
        "0.7c-0.8bi",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-3.0i",
        Up,
        Down,
        "0.8-0.8aci",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-3.0i",
        Nearest,
        Nearest,
        "0.8-0.8aci",
        Greater,
        Greater,
    );
}
