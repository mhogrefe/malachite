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
    complex_big_exponent_float_asec_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_asec_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.asec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asec_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.asec_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "2.0-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.35522809214877623394010257366061i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.355228092148776233940102573661i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-0.355228092148776233940102573661i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-0.35522809214877623394010257366061i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-0.35522809214877623394010257366061i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.5290045660058548392398603559496-0.25i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.529004566005854839239860355951-0.50i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.5290045660058548392398603559496-0.50i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.529004566005854839239860355951-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.529004566005854839239860355951-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.529003-0.35522809214877621i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.5290051-0.35522809214877626i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.529003-0.35522809214877626i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.5290051-0.35522809214877621i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.5290051-0.35522809214877621i",
        Greater,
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
        "1.570",
        Less,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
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
    test("-Infinity", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "Infinity*i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.570+0.88i", Less, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "1.570-0.906i", Less, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.023+0.50i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.023-0.531i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "2.094", Less, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "2.094", Less, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "1.910", Less, Equal);
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.973+0.211i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.047", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.9043-1.06i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "0.7852-72.0i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "3.141+1.31i", Less, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.4512+0.16i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.1035+0.781i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.918+0.906i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3262-0.266i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.891-0.359i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.570+0.38i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-0.328i",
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
        "1.570",
        Less,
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
        "1.570",
        Less,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "1.570+0.121i", Less, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+0.469i",
        Less,
        Less,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.047", Less, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.31i", Equal, Less);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141+1.31i",
        Less,
        Less,
    );
    test("0.5i", 10, 5, Nearest, Floor, "1.570+1.44i", Less, Less);
    test("-0.0-0.5i", 10, 5, Nearest, Floor, "1.570-1.5i", Less, Less);
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.9980+0.406i",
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
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+NaN*i",
        Less,
        Equal,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570",
        Less,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-0.906i",
        Less,
        Less,
    );
    test("1.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_asec_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.asec_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().asec_prec(prec_re, prec_im),
                x.asec_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0-0.25i", Greater, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-0.35522809214877623394010257366061i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.529004566005854839239860355951-0.25i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.5290051-0.35522809214877621i",
        Greater,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("NaN-Infinity*i", 10, 5, "1.570", Less, Equal);
    test("Infinity", 10, 5, "1.570", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.570", Less, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("Infinity+NaN*i", 10, 5, "1.570", Less, Equal);
    test("-Infinity", 10, 5, "1.570", Less, Equal);
    test("-Infinity-0.0i", 10, 5, "1.570", Less, Equal);
    test("-Infinity+1.0i", 10, 5, "1.570", Less, Equal);
    test("-Infinity-Infinity*i", 10, 5, "1.570", Less, Equal);
    test("0.0", 10, 5, "Infinity*i", Equal, Equal);
    test("-0.0", 10, 5, "Infinity*i", Equal, Equal);
    test("-0.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity*i", Equal, Equal);
    test("1.0", 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "3.141", Less, Equal);
    test("-1.0-0.0i", 10, 5, "3.141", Less, Equal);
    test("1.0i", 10, 5, "1.570+0.88i", Less, Less);
    test("-1.0i", 10, 5, "1.570-0.88i", Less, Greater);
    test("-1.0+1.0i", 10, 5, "2.023+0.531i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "2.023-0.531i", Greater, Less);
    test("-2.0", 10, 5, "2.094", Less, Equal);
    test("-2.0-0.0i", 10, 5, "2.094", Less, Equal);
    test("-3.0-0.0i", 10, 5, "1.910", Less, Equal);
    test("-2.0+1.0i", 10, 5, "1.973+0.22i", Greater, Greater);
    test("2.0", 10, 5, "1.047", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.9043-1.06i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "0.7852-68.0i", Less, Greater);
    test("-0.5", 10, 5, "3.141+1.31i", Less, Less);
    test("3.0+4.0i", 10, 5, "1.4512+0.164i", Less, Greater);
    test("0.6+0.8i", 10, 5, "1.1035+0.781i", Less, Less);
    test("-0.4+0.8i", 10, 5, "1.918+0.906i", Greater, Less);
    test("2.0-2.0i", 10, 5, "1.3262-0.25i", Less, Greater);
    test("-1.5-1.5i", 10, 5, "1.891-0.344i", Less, Greater);
    test("2.5i", 10, 5, "1.570+0.391i", Less, Greater);
    test("-0.0-3.0i", 10, 5, "1.570-0.328i", Less, Less);
    test("Infinity+1.0i", 10, 5, "1.570", Less, Equal);
    test("-Infinity-1.0i", 10, 5, "1.570", Less, Equal);
    test("2.0+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("-2.0-Infinity*i", 10, 5, "1.570", Less, Equal);
    test("-Infinity+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("8.0i", 10, 5, "1.570+0.12i", Less, Greater);
    test("-0.0+2.0i", 10, 5, "1.570+0.484i", Less, Greater);
    test("2.0-0.0i", 10, 5, "1.047", Less, Equal);
    test("0.5", 10, 5, "1.31i", Equal, Less);
    test("-0.5-0.0i", 10, 5, "3.141+1.31i", Less, Less);
    test("0.5i", 10, 5, "1.570+1.44i", Less, Less);
    test("-0.0-0.5i", 10, 5, "1.570-1.44i", Less, Greater);
    test("1.25+0.75i", 10, 5, "0.9980+0.406i", Greater, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "1.570+NaN*i", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "1.570", Less, Equal);
    test("-Infinity+NaN*i", 10, 5, "1.570", Less, Equal);
    test("-0.0-1.0i", 10, 5, "1.570-0.88i", Less, Greater);
}

#[test]
#[should_panic]
fn asec_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asec_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asec_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec(0, 10);
}

#[test]
#[should_panic]
fn asec_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn asec_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn asec_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec(10, 0);
}

#[test]
#[should_panic]
fn asec_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn asec_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asec_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asec_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.asec_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asec_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asec_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .asec_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the imaginary part is the negative of that of the inverse cosecant
    let (y, _, o_im_alt) = x.acsc_prec_round_ref(prec_re, prec_im, Nearest, -rm_im);
    if z.imaginary.is_nan() {
        assert!(y.imaginary.is_nan());
    } else {
        assert_eq!(-y.imaginary, z.imaginary);
    }
    assert_eq!(o_im_alt.reverse(), o_im);
    // - agrees with the function of a `BigExponentFloat` on the real axis
    if x.imaginary == 0u32 && x.real.ge_abs(&1u32) {
        let (y, o) = x.real.asec_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn asec_prec_round_properties() {
    complex_big_exponent_float_asec_part_precs_and_rms_gen()
        .test_properties(asec_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asec_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.asec_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asec_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asec_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.asec_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asec_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(asec_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn asec_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asec_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).asec_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "5.eE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "5.deE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "5.eE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "5.deE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "5.eE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-5.eE+18i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-5000000000000000000000+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000+f.fcE-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-5000000000000000000000+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-5000000000000000000000+f.fcE-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4+f.fcE-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4+f.fcE-5000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.2+1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "1.9-0.e18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "1.a-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "1.a-0.e18i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.a+3.34E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.a8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.a+3.34E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.a8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.a8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.6+3.34E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "2.6+3.34E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "2.8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.8+3.33E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+4.aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+4.9eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+4.aE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+4.9eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.1+4.9eE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "1.9+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "1.a+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "1.9+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "1.a+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "1.9+0.7b4i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.4E-10000000000000000000000+1.518i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.6E-10000000000000000000000+1.51i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.4E-10000000000000000000000+1.518i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.6E-10000000000000000000000+1.51i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.4E-10000000000000000000000+1.51i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.9+1.72i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.a+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.9+1.72i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.a+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.9+1.718i",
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
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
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
        "1.9+8.04E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+8.04E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+8.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+8.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+1.008E-30000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+1.0E-30000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-30000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-10000000000000000000000i",
        Less,
        Greater,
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
    test("1.4+0.ci", Floor, Ceiling, "0.f8+0.68ai", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "1.0+0.688i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.f8+0.68ai", Less, Greater);
    test("1.4+0.ci", Up, Down, "1.0+0.688i", Greater, Less);
    test("1.4+0.ci", Nearest, Nearest, "1.0+0.68ai", Greater, Greater);
    test("-2.2+1.ei", Floor, Ceiling, "1.d+0.3d5i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "1.e+0.3d4i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "1.d+0.3d5i", Less, Greater);
    test("-2.2+1.ei", Up, Down, "1.e+0.3d4i", Greater, Less);
    test("-2.2+1.ei", Nearest, Nearest, "1.d+0.3d4i", Less, Less);
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "f.8E-7+1.008E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.0E-6+1.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "f.8E-7+1.008E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.0E-6+1.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.0E-6+1.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.f8+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "1.0+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.f8+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "1.0+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "1.0+0.c3ci",
        Greater,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn asec_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asec_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).asec_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "0.e8+1.0f8i",
        Greater,
        Less,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "0.e78+1.1i", Less, Greater);
    test(
        "2.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.3+0.373i",
        Greater,
        Less,
    );
    test("2.0+1.0i", 10, 5, Floor, Up, "1.2b+0.38i", Less, Greater);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.b+0.75i",
        Greater,
        Less,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "1.ad+0.78i", Less, Greater);
    test(
        "-2.0-0.1i",
        5,
        10,
        Nearest,
        Nearest,
        "2.2-0.049ci",
        Greater,
        Greater,
    );
    test("-2.0-0.1i", 10, 5, Floor, Up, "2.17-0.04ci", Less, Less);
    // - a part is tiny, and close to a number with few bits
    test(
        "0.8+3.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "7.0E-20+1.51i",
        Greater,
        Less,
    );
    test(
        "0.8+3.0E-20i",
        10,
        5,
        Floor,
        Up,
        "6.ecE-20+1.6i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-40i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-20+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-40i",
        10,
        5,
        Floor,
        Up,
        "1.0E-20+1.0E-20i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.1+4.9eE-21i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "1.0c+4.cE-21i",
        Less,
        Greater,
    );
    test(
        "-0.8+3.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "3.2+1.51i",
        Less,
        Less,
    );
    test(
        "-0.8+3.0E-20i",
        10,
        5,
        Floor,
        Up,
        "3.24+1.6i",
        Less,
        Greater,
    );
    test(
        "0.4-1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "4.4E-20-2.1i",
        Greater,
        Greater,
    );
    test("0.4-1.0E-20i", 10, 5, Floor, Up, "4.2E-20-2.2i", Less, Less);
    // - the real part is close to a number with few bits, but not tiny
    test(
        "1.23b5dfbfd97b67a2fc6dde0cee70eecf7840eb05ffdf032c94+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8+1.9bE-100i",
        Less,
        Less,
    );
    test(
        "1.23b5dfbfd97b67a2fc6dde0cee70eecf7840eb05ffdf032c94+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.8+1.aE-100i",
        Less,
        Greater,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "1.0000000000000000800000000000000035555555555555556b05b05b05b+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8+1.0E-92i",
        Greater,
        Greater,
    );
    test(
        "1.0000000000000000800000000000000035555555555555556b05b05b05b+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-9+1.0E-92i",
        Less,
        Greater,
    );
}
