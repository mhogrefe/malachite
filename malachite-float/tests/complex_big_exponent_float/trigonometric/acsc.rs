// Copyright © 2027 Mikhail Hogrefe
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
    complex_big_exponent_float_acsc_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_acsc_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.acsc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acsc_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.acsc_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.031+0.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031+0.355228092148776233940102573661i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062+0.35522809214877623394010257366061i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031+0.355228092148776233940102573661i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062+0.35522809214877623394010257366061i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031+0.35522809214877623394010257366061i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.04179176078904177999146133568871+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.041791760789041779991461335688764+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.04179176078904177999146133568871+0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.041791760789041779991461335688764+0.25i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.04179176078904177999146133568871+0.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.041791737+0.35522809214877626i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.04179180+0.35522809214877621i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.041791737+0.35522809214877626i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.04179180+0.35522809214877621i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.041791737+0.35522809214877621i",
        Less,
        Less,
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
    test(
        "0.0",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-0.0",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "-0.906i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.88i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4521-0.531i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4521+0.50i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-0.5234", Greater, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5234",
        Greater,
        Equal,
    );
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "-0.3398", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4014-0.22i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.5234", Less, Equal);
    test("0.5-0.5i", 10, 5, Nearest, Floor, "0.6660+1.0i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.7852+68.0i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-1.570-1.38i", Greater, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.11877-0.164i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.46631-0.812i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.34717-0.938i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.2446+0.25i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.31982+0.344i",
        Greater,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "-0.391i", Equal, Less);
    test("-0.0-3.0i", 10, 5, Nearest, Floor, "0.31i", Equal, Less);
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
    test("8.0i", 10, 5, Nearest, Floor, "-0.12i", Equal, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "-0.484i", Equal, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "0.5234", Less, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.570-1.38i", Less, Less);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570-1.38i",
        Greater,
        Less,
    );
    test("0.5i", 10, 5, Nearest, Floor, "-1.5i", Equal, Less);
    test("-0.0-0.5i", 10, 5, Nearest, Floor, "1.44i", Equal, Less);
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.57324-0.422i",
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
    test("NaN+0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, Nearest, Floor, "NaN*i", Equal, Equal);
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
    test("-0.0-1.0i", 10, 5, Nearest, Floor, "0.88i", Equal, Less);
    test("Infinity", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("2.0-Infinity*i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_acsc_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.acsc_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().acsc_prec(prec_re, prec_im),
                x.acsc_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.031+0.25i", Less, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031+0.35522809214877623394010257366061i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.04179176078904177999146133568871+0.25i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.041791737+0.35522809214877621i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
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
    test("0.0", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("-0.0", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("-0.0i", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("-0.0-0.0i", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("1.0", 10, 5, "1.570", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.570", Less, Equal);
    test("-1.0", 10, 5, "-1.570", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.570", Greater, Equal);
    test("1.0i", 10, 5, "-0.88i", Equal, Greater);
    test("-1.0i", 10, 5, "0.88i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.4521-0.531i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.4521+0.531i", Greater, Greater);
    test("-2.0", 10, 5, "-0.5234", Greater, Equal);
    test("-2.0-0.0i", 10, 5, "-0.5234", Greater, Equal);
    test("-3.0-0.0i", 10, 5, "-0.3398", Less, Equal);
    test("-2.0+1.0i", 10, 5, "-0.4014-0.22i", Greater, Less);
    test("2.0", 10, 5, "0.5234", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.6660+1.06i", Less, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "0.7852+68.0i", Less, Less);
    test("-0.5", 10, 5, "-1.570-1.31i", Greater, Greater);
    test("3.0+4.0i", 10, 5, "0.11877-0.164i", Greater, Less);
    test("0.6+0.8i", 10, 5, "0.46631-0.781i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.34717-0.906i", Less, Greater);
    test("2.0-2.0i", 10, 5, "0.2446+0.25i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "-0.31982+0.344i", Greater, Less);
    test("2.5i", 10, 5, "-0.391i", Equal, Less);
    test("-0.0-3.0i", 10, 5, "0.328i", Equal, Greater);
    test("Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "0.0", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("8.0i", 10, 5, "-0.12i", Equal, Less);
    test("-0.0+2.0i", 10, 5, "-0.484i", Equal, Less);
    test("2.0-0.0i", 10, 5, "0.5234", Less, Equal);
    test("0.5", 10, 5, "1.570-1.31i", Less, Greater);
    test("-0.5-0.0i", 10, 5, "-1.570-1.31i", Greater, Greater);
    test("0.5i", 10, 5, "-1.44i", Equal, Greater);
    test("-0.0-0.5i", 10, 5, "1.44i", Equal, Less);
    test("1.25+0.75i", 10, 5, "0.57324-0.406i", Greater, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "0.88i", Equal, Less);
}

#[test]
#[should_panic]
fn acsc_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acsc_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsc_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsc_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acsc_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec(0, 10);
}

#[test]
#[should_panic]
fn acsc_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn acsc_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn acsc_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec(10, 0);
}

#[test]
#[should_panic]
fn acsc_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn acsc_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acsc_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acsc_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.acsc_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acsc_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acsc_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .acsc_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).acsc_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the function of a `BigExponentFloat` on the real axis
    if x.imaginary == 0u32 && x.real.ge_abs(&1u32) {
        let (y, o) = x.real.acsc_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn acsc_prec_round_properties() {
    complex_big_exponent_float_acsc_part_precs_and_rms_gen()
        .test_properties(acsc_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acsc_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.acsc_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acsc_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acsc_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.acsc_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acsc_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(acsc_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn acsc_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acsc_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acsc_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "1.9-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.a-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.a-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.d-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.a-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.88+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.9+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "0.88+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "0.9+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.88+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-5000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.a-f.fcE-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.9-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.9-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.a-f.fcE-5000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.9-1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-10000000000000000000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-10000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "b.0E-10000000000000000000001-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "b.8E-10000000000000000000001-0.e18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-10000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "-b.8E-10000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "-b.0E-10000000000000000000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "-b.0E-10000000000000000000001+0.e1ci",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "-b.8E-10000000000000000000001+0.e18i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "-b.8E-10000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-20000000000000000000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-20000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "b.0E-20000000000000000000001-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "b.8E-20000000000000000000001-0.e18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-20000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e8-3.33E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.f-3.34E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e8-3.34E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.f-3.33E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.f-3.33E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.f-3.33E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.e8-3.34E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.e8-3.34E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.f-3.33E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.f-3.33E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.8-4.9eE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.88-4.aE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.8-4.aE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.88-4.9eE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.88-4.9eE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "3.8E-10000000000000000000001-0.7b2i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "3.aE-10000000000000000000001-0.7b4i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "3.8E-10000000000000000000001-0.7b4i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "3.aE-10000000000000000000001-0.7b2i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "3.aE-10000000000000000000001-0.7b4i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-1.51i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.518i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.518i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-1.51i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.51i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.cE-10000000000000000000000-1.718i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.dE-10000000000000000000000-1.72i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.cE-10000000000000000000000-1.72i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.dE-10000000000000000000000-1.718i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.dE-10000000000000000000000-1.718i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-f.fcE-20000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.0E-10000000000000000000000-f.fcE-20000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001-8.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001-8.04E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "7.cE-10000000000000000000001-8.04E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "8.0E-10000000000000000000001-8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001-8.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000-1.008E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000-1.008E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000-1.0E-30000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-30000000000000000000001-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-30000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-30000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-30000000000000000000000-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-30000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.6E-10000000000000000000001+2.5bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.7E-10000000000000000000001+2.5aE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "1.6E-10000000000000000000001+2.5bE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "1.7E-10000000000000000000001+2.5aE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.7E-10000000000000000000001+2.5aE-10000000000000000000001i",
        Greater,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.9-0.688i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.98-0.68ai", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.9-0.68ai", Less, Less);
    test("1.4+0.ci", Up, Down, "0.98-0.688i", Greater, Greater);
    test("1.4+0.ci", Nearest, Nearest, "0.9-0.68ai", Less, Less);
    test("-2.2+1.ei", Floor, Ceiling, "-0.44-0.3d4i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "-0.4-0.3d5i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "-0.4-0.3d5i", Greater, Less);
    test("-2.2+1.ei", Up, Down, "-0.44-0.3d4i", Less, Greater);
    test("-2.2+1.ei", Nearest, Nearest, "-0.44-0.3d4i", Less, Greater);
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.9-1.0E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.a-1.008E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.9-1.008E-6i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.a-1.0E-6i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.9-1.0E-6i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.9-0.c38i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.98-0.c3ci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.9-0.c3ci",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.98-0.c38i",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.9-0.c3ci",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn acsc_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acsc_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acsc_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "0.a8-1.0f8i",
        Less,
        Greater,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "0.aa8-1.1i", Less, Less);
    test(
        "2.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.68-0.373i",
        Greater,
        Greater,
    );
    test("2.0+1.0i", 10, 5, Floor, Up, "0.66c-0.38i", Less, Less);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.1b-0.75i",
        Greater,
        Greater,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "-0.1b48-0.78i", Less, Less);
    test(
        "-0.1-0.1i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.c8+3.1fi",
        Greater,
        Greater,
    );
    test("-0.1-0.1i", 10, 5, Floor, Up, "-0.c8c+3.2i", Less, Greater);
    // - a part is tiny, and close to a number with few bits
    test(
        "1.0E+20+1.0E+20i",
        5,
        10,
        Nearest,
        Nearest,
        "8.0E-21-8.0E-21i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0E+20i",
        10,
        5,
        Floor,
        Up,
        "7.feE-21-8.8E-21i",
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
        "3.0E+20+2.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "5.4E-21-3.8eE-61i",
        Less,
        Greater,
    );
    test(
        "3.0E+20+2.0E-20i",
        10,
        5,
        Floor,
        Up,
        "5.54E-21-3.aE-61i",
        Less,
        Less,
    );
    test(
        "1.0E-20+3.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.bE-21-0.53ei",
        Greater,
        Less,
    );
    test(
        "1.0E-20+3.0i",
        10,
        5,
        Floor,
        Up,
        "1.af8E-21-0.54i",
        Less,
        Less,
    );
    test(
        "3.0+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "0.58-1.e28E-21i",
        Greater,
        Greater,
    );
    test(
        "3.0+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "0.56e-1.fE-21i",
        Less,
        Less,
    );
    // - the real part is close to a number with few bits, but not tiny
    test(
        "2.15f8ee756d3b81e5f56559a4dc0231ffc49e15f5e4fd0aa94a+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8-4.3E-101i",
        Less,
        Greater,
    );
    test(
        "2.15f8ee756d3b81e5f56559a4dc0231ffc49e15f5e4fd0aa94a+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.8-4.4E-101i",
        Less,
        Less,
    );
    // - the imaginary part is close to a number with few bits, but not tiny
    test(
        "1.0E-100+1.eb45dc88defecfc84d1dc4fd06f8b7b08a2a28ed18929c7f6ei",
        5,
        10,
        Nearest,
        Nearest,
        "3.eE-101-0.8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100+1.eb45dc88defecfc84d1dc4fd06f8b7b08a2a28ed18929c7f6ei",
        10,
        5,
        Floor,
        Up,
        "3.daE-101-0.8i",
        Less,
        Less,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "100000000.000000002aaaaaaaaaaaaaaaafa4fa4fa4fa4fa4fad602b580ad602b5819+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8-1.0E-116i",
        Greater,
        Greater,
    );
    test(
        "100000000.000000002aaaaaaaaaaaaaaaafa4fa4fa4fa4fa4fad602b580ad602b5819+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-9-1.1E-116i",
        Less,
        Less,
    );
    // - the imaginary part is tiny, but it is hard to tell on which side of a number with few bits
    //   it is
    test(
        "1.0E-100-ffffffff.ffffffffd5555555555555555a4fa4fa4fa4fa4fa473f1e9c9473f1e9ca2i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-116+1.0E-8i",
        Greater,
        Less,
    );
    test(
        "1.0E-100-ffffffff.ffffffffd5555555555555555a4fa4fa4fa4fa4fa473f1e9c9473f1e9ca2i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-117+1.1E-8i",
        Less,
        Greater,
    );
}
