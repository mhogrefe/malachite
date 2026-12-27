// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::Conjugate;
use malachite_base::num::comparison::traits::PartialOrdAbs;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_atan_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_atan_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.atan_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().atan_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.atan_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "1.0-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.3787340056905160052165581931379i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.37873400569051600521655819313827i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-0.37873400569051600521655819313827i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-0.3787340056905160052165581931379i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.3787340056905160052165581931379i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.519694272943093922868362239761-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.5196942729430939228683622397628-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.519694272943093922868362239761-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.5196942729430939228683622397628-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.519694272943093922868362239761-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.5196934-0.37873400569051596i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.519695-0.37873400569051602i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.5196934-0.37873400569051602i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.519695-0.37873400569051596i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.5196934-0.37873400569051602i",
        Less,
        Less,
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
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test("NaN-Infinity*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test("Infinity", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
    test("1.0i", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test("-1.0i", 10, 5, Nearest, Floor, "-Infinity*i", Equal, Equal);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0176+0.391i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.0176-0.406i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.1074", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "-1.1074", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-1.2", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1777+0.172i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.1074", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.55371-0.406i",
        Greater,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.4639", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.449+0.16i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.80566+0.531i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6797+0.688i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3105-0.242i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2168-0.31i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.570+0.422i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-0.359i",
        Less,
        Less,
    );
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "1.570+0.12i", Less, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+0.531i",
        Less,
        Less,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.1074", Greater, Equal);
    test("0.5", 10, 5, Nearest, Floor, "0.4639", Greater, Equal);
    test("-0.5-0.0i", 10, 5, Nearest, Floor, "-0.4639", Less, Equal);
    test("0.5i", 10, 5, Nearest, Floor, "0.531i", Equal, Less);
    test("-0.0-0.5i", 10, 5, Nearest, Floor, "-0.562i", Equal, Less);
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.99707+0.25i",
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
    test("NaN+Infinity*i", 10, 5, Nearest, Floor, "NaN", Equal, Equal);
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570",
        Greater,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN", Equal, Equal);
    test("1.0i", 20, 20, Exact, Exact, "Infinity*i", Equal, Equal);
    test("-1.0i", 20, 20, Exact, Exact, "-Infinity*i", Equal, Equal);
}

#[test]
fn test_atan_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.atan_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().atan_prec(prec_re, prec_im),
                x.atan_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0-0.50i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-0.3787340056905160052165581931379i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.519694272943093922868362239761-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.5196934-0.37873400569051602i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("Infinity", 10, 5, "1.570", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("Infinity+NaN*i", 10, 5, "1.570", Less, Equal);
    test("-Infinity", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.570", Greater, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "0.7852", Less, Equal);
    test("1.0-0.0i", 10, 5, "0.7852", Less, Equal);
    test("-1.0", 10, 5, "-0.7852", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-0.7852", Greater, Equal);
    test("1.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-1.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-1.0+1.0i", 10, 5, "-1.0176+0.406i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-1.0176-0.406i", Less, Less);
    test("-2.0", 10, 5, "-1.1074", Less, Equal);
    test("-2.0-0.0i", 10, 5, "-1.1074", Less, Equal);
    test("-3.0-0.0i", 10, 5, "-1.2", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-1.1777+0.172i", Greater, Less);
    test("2.0", 10, 5, "1.1074", Greater, Equal);
    test("0.5-0.5i", 10, 5, "0.55371-0.406i", Greater, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.4639", Less, Equal);
    test("3.0+4.0i", 10, 5, "1.449+0.16i", Greater, Less);
    test("0.6+0.8i", 10, 5, "0.80566+0.531i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.6797+0.719i", Less, Greater);
    test("2.0-2.0i", 10, 5, "1.3105-0.242i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-1.2168-0.31i", Less, Less);
    test("2.5i", 10, 5, "1.570+0.422i", Less, Less);
    test("-0.0-3.0i", 10, 5, "1.570-0.344i", Less, Greater);
    test("Infinity+1.0i", 10, 5, "1.570", Less, Equal);
    test("-Infinity-1.0i", 10, 5, "-1.570", Greater, Equal);
    test("2.0+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("-2.0-Infinity*i", 10, 5, "-1.570", Greater, Equal);
    test("-Infinity+Infinity*i", 10, 5, "-1.570", Greater, Equal);
    test("8.0i", 10, 5, "1.570+0.12i", Less, Less);
    test("-0.0+2.0i", 10, 5, "1.570+0.562i", Less, Greater);
    test("2.0-0.0i", 10, 5, "1.1074", Greater, Equal);
    test("0.5", 10, 5, "0.4639", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "-0.4639", Less, Equal);
    test("0.5i", 10, 5, "0.562i", Equal, Greater);
    test("-0.0-0.5i", 10, 5, "-0.562i", Equal, Less);
    test("1.25+0.75i", 10, 5, "0.99707+0.266i", Greater, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "-1.570", Greater, Equal);
    test("-0.0-1.0i", 10, 5, "-Infinity*i", Equal, Equal);
}

#[test]
#[should_panic]
fn atan_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atan_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atan_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atan_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atan_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec(0, 10);
}

#[test]
#[should_panic]
fn atan_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn atan_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn atan_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec(10, 0);
}

#[test]
#[should_panic]
fn atan_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn atan_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atan_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn atan_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.atan_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.atan_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().atan_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .atan_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.real != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).atan_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real.is_finite() {
        let (y, o) = x.real.atan_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real == 0u32 && x.imaginary.le_abs(&1u32) {
        let (y, o) = x.imaginary.atanh_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
    }
}

#[test]
fn atan_prec_round_properties() {
    complex_big_exponent_float_atan_part_precs_and_rms_gen()
        .test_properties(atan_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn atan_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.atan_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.atan_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().atan_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.atan_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn atan_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(atan_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn atan_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.atan_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).atan_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E-10000000000000000000001",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.008E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-20000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-20000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000-4.feE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.2E-10000000000000000000000-5.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "3.2E-10000000000000000000000-4.feE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.c8+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.d+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.d+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.c8+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.c8+8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.d+7.feE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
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
        "0.c8+8.0E-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "0.d+7.feE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "0.c8+8.0E-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "0.d+7.feE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8+8.0E-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.d+2.efE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.d+2.efE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.c8+2.fE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "-0.d-2.efE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "-0.c8-2.fE+18i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "-0.c8-2.fE+18i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "-0.d-2.efE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "-0.c8-2.fE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e+1.2cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.e8+1.2b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e+1.2cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.e8+1.2b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.e8+1.2b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.e8+1.2cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.e+1.2b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.e+1.2cE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.e8+1.2b8E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.e8+1.2b8E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.1+3.34E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.2+3.33E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.1+3.34E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.2+3.33E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2+3.33E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "1.9+0.8cci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "1.a+0.8c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "1.9+0.8cci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "1.a+0.8c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "1.9+0.8c8i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.74+c.dE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.78+c.ccE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.74+c.dE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.78+c.ccE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.78+c.ccE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.5E-10000000000000000000000+0.8cci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.6E-10000000000000000000000+0.8c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.5E-10000000000000000000000+0.8cci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.6E-10000000000000000000000+0.8c8i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.5E-10000000000000000000000+0.8c8i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "1.9",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "1.a",
        Greater,
        Equal,
    );
    test("1.0E+10000000000000000000000", Down, Up, "1.9", Less, Equal);
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "1.a",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "1.9",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "1.9+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.a+f.fcE-20000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9+1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+7.feE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+f.fcE-30000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-2.5aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-2.5bE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9-2.5bE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a-2.5aE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-2.5aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.f8+0.43i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "1.0+0.42ei", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.f8+0.43i", Less, Greater);
    test("1.4+0.ci", Up, Down, "1.0+0.42ei", Greater, Less);
    test("1.4+0.ci", Nearest, Nearest, "1.0+0.43i", Greater, Greater);
    test("-2.2+1.ei", Floor, Ceiling, "-1.5+0.38ai", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "-1.4+0.389i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "-1.4+0.38ai", Greater, Greater);
    test("-2.2+1.ei", Up, Down, "-1.5+0.389i", Less, Less);
    test("-2.2+1.ei", Nearest, Nearest, "-1.5+0.389i", Less, Less);
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "0.c8+8.04E-13i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "0.d+8.0E-13i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "0.c8+8.04E-13i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "0.d+8.0E-13i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "0.c8+8.0E-13i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.c8+0.70ei",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.d+0.70ci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c8+0.70ei",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.d+0.70ci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c8+0.70ei",
        Less,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn atan_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.atan_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).atan_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "0.9+0.67i",
        Greater,
        Less,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "0.8d8+0.68i", Less, Greater);
    test(
        "2.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.3+0.2c6i",
        Greater,
        Greater,
    );
    test("2.0+1.0i", 10, 5, Floor, Up, "1.2d8+0.2ei", Less, Greater);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-1.7+0.8i",
        Less,
        Less,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "-1.6c+0.88i", Less, Greater);
    test(
        "0.1+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.d+1.bb8i",
        Greater,
        Less,
    );
    test("0.1+1.0i", 10, 5, Floor, Up, "0.cd+1.ci", Less, Greater);
    test(
        "1.0E-20+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.9+0.8c8i",
        Less,
        Less,
    );
    test("1.0E-20+2.0i", 10, 5, Floor, Up, "1.92+0.9i", Less, Greater);
    // - a part is tiny, and close to a number with few bits
    test(
        "1.0E-20+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-20+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "1.0E-20+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+0.8i",
        5,
        10,
        Nearest,
        Nearest,
        "1.5E-20+0.8c8i",
        Less,
        Less,
    );
    test(
        "1.0E-20+0.8i",
        10,
        5,
        Floor,
        Up,
        "1.55E-20+0.9i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "0.78+c.ccE-21i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "0.76a+d.0E-21i",
        Less,
        Greater,
    );
    test(
        "2.0E-40+3.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "2.0E-40+3.0E-20i",
        Less,
        Less,
    );
    test(
        "2.0E-40+3.0E-20i",
        10,
        5,
        Floor,
        Up,
        "2.0E-40+3.2E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.9+3.0E-40i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+3.0i",
        10,
        5,
        Floor,
        Up,
        "1.92+3.0E-40i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E+20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.9+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E+20i",
        10,
        5,
        Floor,
        Up,
        "1.92+1.0E-20i",
        Less,
        Greater,
    );
    // - the real part is close to a number with few bits, but not tiny
    test(
        "0.8bda7adf9a3a5218bcb2403c412226645333bf517bd5f9be41+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8+c.54E-101i",
        Less,
        Greater,
    );
    test(
        "0.8bda7adf9a3a5218bcb2403c412226645333bf517bd5f9be41+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.8+c.8E-101i",
        Less,
        Greater,
    );
    // - the imaginary part is close to a number with few bits, but not tiny
    test(
        "1.0E-100+0.764d4f5d5a2bcd944a3b887196c234e9f32657a0b7d69a412ei",
        5,
        10,
        Nearest,
        Nearest,
        "1.4E-100+0.8i",
        Less,
        Less,
    );
    test(
        "1.0E-100+0.764d4f5d5a2bcd944a3b887196c234e9f32657a0b7d69a412ei",
        10,
        5,
        Floor,
        Up,
        "1.458E-100+0.88i",
        Less,
        Greater,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "0.00000001000000000000000055555555555555557777777777+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8+1.0E-100i",
        Greater,
        Greater,
    );
    test(
        "0.00000001000000000000000055555555555555557777777777+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-9+1.0E-100i",
        Less,
        Greater,
    );
    // - the imaginary part is tiny, but it is hard to tell on which side of a number with few bits
    //   it is
    test(
        "1.0E-100-0.00000000ffffffffffffffffaaaaaaaaaaaaaaaacccccccccdi",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-100-1.0E-8i",
        Less,
        Greater,
    );
    test(
        "1.0E-100-0.00000000ffffffffffffffffaaaaaaaaaaaaaaaacccccccccdi",
        10,
        5,
        Floor,
        Up,
        "1.0E-100-1.1E-8i",
        Less,
        Less,
    );
}
