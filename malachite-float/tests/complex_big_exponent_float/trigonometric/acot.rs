// Copyright © 2026 Mikhail Hogrefe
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
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_acot_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_acot_prec_round() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.acot_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acot_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.acot_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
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
        "0.031+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.062+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.031+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.062+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.062+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031+0.37873400569051600521655819313827i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062+0.3787340056905160052165581931379i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031+0.37873400569051600521655819313827i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062+0.3787340056905160052165581931379i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.062+0.3787340056905160052165581931379i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.051102053851802696362959451877924+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.05110205385180269636295945187797+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.051102053851802696362959451877924+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.05110205385180269636295945187797+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.05110205385180269636295945187797+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.05110204+0.37873400569051602i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.051102102+0.37873400569051596i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.05110204+0.37873400569051602i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.051102102+0.37873400569051596i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.05110204+0.37873400569051602i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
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
    test("1.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.7852", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.7852", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-0.7852", Greater, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7852",
        Greater,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "-Infinity*i", Equal, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.55371-0.406i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.55371+0.391i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.4639", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-0.4639", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.32178", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3926-0.180i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.4639", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.0176+0.391i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+9.9e-31i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.1074", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.12244-0.164i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.76465-0.562i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.89160-0.719i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.2598+0.234i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3545+0.297i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "-0.44i", Equal, Less);
    test("-0.0-3.0i", 10, 5, Nearest, Floor, "0.344i", Equal, Less);
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "-0.133i", Equal, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "-0.562i", Equal, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "0.4639", Greater, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.1074", Greater, Equal);
    test("-0.5-0.0i", 10, 5, Nearest, Floor, "-1.1074", Less, Equal);
    test("0.5i", 10, 5, Nearest, Floor, "1.570-0.562i", Less, Less);
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+0.531i",
        Less,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.5742-0.266i",
        Greater,
        Less,
    );
    test(
        "2.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("NaN+Infinity*i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "0.0",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test("1.0i", 20, 20, Exact, Exact, "-Infinity*i", Equal, Equal);
    test("-1.0i", 20, 20, Exact, Exact, "Infinity*i", Equal, Equal);
    test("Infinity+1.0i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN", Equal, Equal);
}

#[test]
fn test_acot_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.acot_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().acot_prec(prec_re, prec_im),
                x.acot_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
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
        "0.062+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.062+0.3787340056905160052165581931379i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.05110205385180269636295945187797+0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.05110204+0.37873400569051602i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity", 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("0.0", 10, 5, "1.570", Less, Equal);
    test("-0.0", 10, 5, "1.570", Less, Equal);
    test("-0.0i", 10, 5, "1.570", Less, Equal);
    test("-0.0-0.0i", 10, 5, "1.570", Less, Equal);
    test("1.0", 10, 5, "0.7852", Less, Equal);
    test("1.0-0.0i", 10, 5, "0.7852", Less, Equal);
    test("-1.0", 10, 5, "-0.7852", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-0.7852", Greater, Equal);
    test("1.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-1.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-1.0+1.0i", 10, 5, "-0.55371-0.406i", Less, Less);
    test("-1.0-1.0i", 10, 5, "-0.55371+0.406i", Less, Greater);
    test("-2.0", 10, 5, "-0.4639", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-0.4639", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-0.32178", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.3926-0.172i", Greater, Greater);
    test("2.0", 10, 5, "0.4639", Greater, Equal);
    test("0.5-0.5i", 10, 5, "1.0176+0.406i", Greater, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "1.570+9.9e-31i", Less, Less);
    test("-0.5", 10, 5, "-1.1074", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.12244-0.16i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.76465-0.531i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.89160-0.719i", Less, Less);
    test("2.0-2.0i", 10, 5, "0.2598+0.242i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "-0.3545+0.31i", Less, Greater);
    test("2.5i", 10, 5, "-0.422i", Equal, Greater);
    test("-0.0-3.0i", 10, 5, "0.344i", Equal, Less);
    test("Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("8.0i", 10, 5, "-0.12i", Equal, Greater);
    test("-0.0+2.0i", 10, 5, "-0.562i", Equal, Less);
    test("2.0-0.0i", 10, 5, "0.4639", Greater, Equal);
    test("0.5", 10, 5, "1.1074", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "-1.1074", Less, Equal);
    test("0.5i", 10, 5, "1.570-0.562i", Less, Less);
    test("-0.0-0.5i", 10, 5, "1.570+0.562i", Less, Greater);
    test("1.25+0.75i", 10, 5, "0.5742-0.266i", Greater, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "Infinity*i", Equal, Equal);
}

#[test]
#[should_panic]
fn acot_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acot_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acot_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acot_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acot_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec(0, 10);
}

#[test]
#[should_panic]
fn acot_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn acot_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn acot_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec(10, 0);
}

#[test]
#[should_panic]
fn acot_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn acot_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acot_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acot_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.acot_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acot_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acot_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if x.imaginary != 0u32 && !x.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .acot_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.real != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).acot_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of a `BigExponentFloat` on the real axis
    if x.imaginary == 0u32 && !x.real.is_nan() && x.real != 0u32 {
        let (y, o) = x.real.acot_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn acot_prec_round_properties() {
    complex_big_exponent_float_acot_part_precs_and_rms_gen()
        .test_properties(acot_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acot_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.acot_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acot_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acot_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.acot_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acot_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(acot_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn acot_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acot_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acot_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.9",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.a",
        Greater,
        Equal,
    );
    test("1.0E-10000000000000000000000", Down, Up, "1.9", Less, Equal);
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.a",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.9",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.a-2.ffE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.9-3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.9-3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.a-2.ffE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.9-3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.c8-2.efE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.d-2.fE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.c8-2.fE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.d-2.efE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.c8-2.fE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "0.d+2.efE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "0.d+2.efE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.c8-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.d-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "0.d-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8-7.feE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d-8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.c8-8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.d-7.feE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8-8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.d+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.c8+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.c8+8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.d+7.feE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.c8+8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8-7.feE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "0.d-8.0E-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "0.c8-8.0E-20000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "0.d-7.feE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8-8.0E-20000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Floor,
        Ceiling,
        "5.4E-10000000000000000000000-1.19i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Ceiling,
        Floor,
        "5.8E-10000000000000000000000-1.198i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Down,
        Up,
        "5.4E-10000000000000000000000-1.198i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Up,
        Down,
        "5.8E-10000000000000000000000-1.19i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Nearest,
        Nearest,
        "5.4E-10000000000000000000000-1.19i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Floor,
        Ceiling,
        "5.4E-10000000000000000000000+1.198i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Ceiling,
        Floor,
        "5.8E-10000000000000000000000+1.19i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Down,
        Up,
        "5.4E-10000000000000000000000+1.198i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Up,
        Down,
        "5.8E-10000000000000000000000+1.19i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Nearest,
        Nearest,
        "5.4E-10000000000000000000000+1.19i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "5.4E-10000000000000000000001-0.8c8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "5.8E-10000000000000000000001-0.8cci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "5.4E-10000000000000000000001-0.8cci",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "5.8E-10000000000000000000001-0.8c8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "5.4E-10000000000000000000001-0.8c8i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.74-3.33E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.78-3.34E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.74-3.34E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.78-3.33E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.78-3.33E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.9-0.8c8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.a-0.8cci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.9-0.8cci",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.a-0.8c8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.9-0.8c8i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.1-c.ccE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.2-c.dE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.1-c.dE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.2-c.ccE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2-c.ccE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.008E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Down,
        Up,
        "-1.008E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Up,
        Down,
        "-1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        Down,
        Up,
        "-f.8E-10000000000000000000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        Up,
        Down,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "-f.8E-10000000000000000000001-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "-1.0E-10000000000000000000000-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "8.0E-10000000000000000000001-7.feE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "8.8E-10000000000000000000001-8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "8.0E-10000000000000000000001-8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "8.8E-10000000000000000000001-7.feE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001-8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-30000000000000000000000-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-30000000000000000000000-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.0E-30000000000000000000000-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.1E-30000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-30000000000000000000000-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-f.fcE-30000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-f.fcE-30000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-2.6E-10000000000000000000001-1.69E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.4E-10000000000000000000001-1.698E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Down,
        Up,
        "-2.4E-10000000000000000000001-1.698E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Up,
        Down,
        "-2.6E-10000000000000000000001-1.69E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.6E-10000000000000000000001-1.698E-10000000000000000000001i",
        Less,
        Less,
    );
    test("0.c+1.4i", Floor, Ceiling, "0.74-0.8c8i", Less, Greater);
    test("0.c+1.4i", Ceiling, Floor, "0.78-0.8cci", Greater, Less);
    test("0.c+1.4i", Down, Up, "0.74-0.8cci", Less, Less);
    test("0.c+1.4i", Up, Down, "0.78-0.8c8i", Greater, Greater);
    test(
        "0.c+1.4i",
        Nearest,
        Nearest,
        "0.78-0.8c8i",
        Greater,
        Greater,
    );
    test("1.e-2.2i", Floor, Ceiling, "0.3e+0.418i", Less, Greater);
    test("1.e-2.2i", Ceiling, Floor, "0.4+0.416i", Greater, Less);
    test("1.e-2.2i", Down, Up, "0.3e+0.418i", Less, Greater);
    test("1.e-2.2i", Up, Down, "0.4+0.416i", Greater, Less);
    test("1.e-2.2i", Nearest, Nearest, "0.3e+0.416i", Less, Less);
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Floor,
        Ceiling,
        "0.c8-10.f8i",
        Less,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Ceiling,
        Floor,
        "0.d-11.0i",
        Greater,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Down,
        Up,
        "0.c8-11.0i",
        Less,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Up,
        Down,
        "0.d-10.f8i",
        Greater,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Nearest,
        Nearest,
        "0.c8-10.f8i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.c8-0.70ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.d-0.70ei",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c8-0.70ei",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.d-0.70ci",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c8-0.70ei",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn acot_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acot_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acot_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
            {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the first approximation is accurate enough
    test(
        "0.8+0.8i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0-0.67i",
        Less,
        Greater,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "1.04-0.68i", Less, Less);
    test(
        "2.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.64-0.2c6i",
        Less,
        Less,
    );
    test("2.0+1.0i", 10, 5, Floor, Up, "0.648-0.2ei", Less, Less);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.26-0.8i",
        Greater,
        Greater,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "-0.264-0.88i", Less, Less);
    test(
        "0.1+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.c8-1.bb8i",
        Greater,
        Greater,
    );
    test("0.1+1.0i", 10, 5, Floor, Up, "0.c5-1.ci", Less, Less);
    test(
        "1.0E-20+0.8i",
        5,
        10,
        Nearest,
        Nearest,
        "1.9-0.8c8i",
        Less,
        Greater,
    );
    test("1.0E-20+0.8i", 10, 5, Floor, Up, "1.92-0.9i", Less, Less);
    // - a part is tiny, and close to a number with few bits
    test(
        "1.0E+20+1.0E+20i",
        5,
        10,
        Nearest,
        Nearest,
        "8.0E-21-8.0E-21i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0E+20i",
        10,
        5,
        Floor,
        Up,
        "8.0E-21-8.0E-21i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-20-1.0E-40i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-21-1.0E-40i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-40-1.0E-20i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-41-1.0E-20i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "0.78-3.33E-21i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "0.76a-3.4E-21i",
        Less,
        Less,
    );
    test(
        "1.0E-20+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "2.0E-21-0.58ci",
        Greater,
        Less,
    );
    test(
        "1.0E-20+3.0i",
        10,
        5,
        Floor,
        Up,
        "1.ff8E-21-0.5ci",
        Less,
        Less,
    );
    test(
        "1.0E-20+3.0E-40i",
        5,
        10,
        Nearest,
        Nearest,
        "1.9-3.0E-40i",
        Less,
        Less,
    );
    test(
        "1.0E-20+3.0E-40i",
        10,
        5,
        Floor,
        Up,
        "1.92-3.0E-40i",
        Less,
        Less,
    );
    // - the real part is close to a number with few bits, but not tiny
    test(
        "1.d49ad7e47c0a2a4d1064f77f44f802bbc5dea54eb05b5a8107+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8-3.adE-101i",
        Less,
        Greater,
    );
    test(
        "1.d49ad7e47c0a2a4d1064f77f44f802bbc5dea54eb05b5a8107+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.8-3.cE-101i",
        Less,
        Less,
    );
    // - the imaginary part is close to a number with few bits, but not tiny
    test(
        "1.0E-100+2.29f8d9d61337dbaab838a8ad954c47c9a6516e38f3d466feedi",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E-101-0.8i",
        Less,
        Less,
    );
    test(
        "1.0E-100+2.29f8d9d61337dbaab838a8ad954c47c9a6516e38f3d466feedi",
        10,
        5,
        Floor,
        Up,
        "4.58E-101-0.8i",
        Less,
        Less,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "ffffffff.ffffffffaaaaaaaaaaaaaaaaa4fa4fa4fa4fa4fa4f1a46f9c4f1a46f9c41+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8-1.0E-116i",
        Less,
        Less,
    );
    test(
        "ffffffff.ffffffffaaaaaaaaaaaaaaaaa4fa4fa4fa4fa4fa4f1a46f9c4f1a46f9c41+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "1.0E-8-1.0E-116i",
        Less,
        Less,
    );
    // - the imaginary part is tiny, but it is hard to tell on which side of a number with few bits
    //   it is
    test(
        "1.0E-100-100000000.0000000055555555555555554fa4fa4fa4fa4fa4fada58502fada58502edi",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-116+1.0E-8i",
        Less,
        Greater,
    );
    test(
        "1.0E-100-100000000.0000000055555555555555554fa4fa4fa4fa4fa4fada58502fada58502edi",
        10,
        5,
        Floor,
        Up,
        "1.0E-116+1.0E-8i",
        Less,
        Greater,
    );
}
