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
    complex_big_exponent_float_atanh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_atanh_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.atanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().atanh_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.atanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.031-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.062-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.031-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.062-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.031-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.031-1.222531606298526481828442874123i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062-1.2225316062985264818284428741245i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031-1.2225316062985264818284428741245i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062-1.222531606298526481828442874123i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031-1.2225316062985264818284428741245i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.039295619685563972132845577174477-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.03929561968556397213284557717453-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.039295619685563972132845577174477-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.03929561968556397213284557717453-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.039295619685563972132845577174477-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.039295614-1.2225316062985263i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.03929567-1.2225316062985265i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.039295614-1.2225316062985265i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.03929567-1.2225316062985263i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.039295614-1.2225316062985265i",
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
    test(
        "1.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test("Infinity", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        Equal,
        Equal,
    );
    test("-Infinity", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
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
    test("1.0i", 10, 5, Nearest, Floor, "0.781i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.812i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4023+1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4023-1.06i",
        Greater,
        Less,
    );
    test(
        "-2.0",
        10,
        5,
        Nearest,
        Floor,
        "-0.5488+1.56i",
        Greater,
        Less,
    );
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5488+1.56i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3467+1.56i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.4023+1.31i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.5488+1.56i", Less, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.4023-0.562i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.04e-30i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.5488", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.11755+1.38i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.35400+0.781i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.2393+0.719i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.2388-1.31i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.30615-1.2i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.19i", Equal, Less);
    test("-0.0-3.0i", 10, 5, Nearest, Floor, "-1.2i", Equal, Less);
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test("8.0i", 10, 5, Nearest, Floor, "1.44i", Equal, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "1.06i", Equal, Less);
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.5488+1.56i",
        Less,
        Less,
    );
    test("0.5", 10, 5, Nearest, Floor, "0.5488", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5488",
        Greater,
        Equal,
    );
    test("0.5i", 10, 5, Nearest, Floor, "0.453i", Equal, Less);
    test("-0.0-0.5i", 10, 5, Nearest, Floor, "-0.469i", Equal, Less);
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.5488+1.06i",
        Less,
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
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.56i",
        Equal,
        Less,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN*i",
        Equal,
        Equal,
    );
    test("-0.0-1.0i", 10, 5, Nearest, Floor, "-0.812i", Equal, Less);
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("1.0", 20, 20, Exact, Exact, "Infinity", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "-Infinity", Equal, Equal);
}

#[test]
fn test_atanh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.atanh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().atanh_prec(prec_re, prec_im),
                x.atanh_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.031-1.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.031-1.2225316062985264818284428741245i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.039295619685563972132845577174477-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.039295614-1.2225316062985265i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity", 10, 5, "1.56i", Equal, Less);
    test("Infinity-0.0i", 10, 5, "1.56i", Equal, Less);
    test("Infinity-2.0i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "1.56i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "Infinity", Equal, Equal);
    test("1.0-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("-1.0", 10, 5, "-Infinity", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "-Infinity", Equal, Equal);
    test("1.0i", 10, 5, "0.781i", Equal, Less);
    test("-1.0i", 10, 5, "-0.781i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.4023+1.0i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.4023-1.0i", Greater, Greater);
    test("-2.0", 10, 5, "-0.5488+1.56i", Greater, Less);
    test("-2.0-0.0i", 10, 5, "-0.5488+1.56i", Greater, Less);
    test("-3.0-0.0i", 10, 5, "-0.3467+1.56i", Less, Less);
    test("-2.0+1.0i", 10, 5, "-0.4023+1.31i", Greater, Less);
    test("2.0", 10, 5, "0.5488+1.56i", Less, Less);
    test("0.5-0.5i", 10, 5, "0.4023-0.562i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.5488", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.11755+1.44i", Greater, Greater);
    test("0.6+0.8i", 10, 5, "0.35400+0.812i", Less, Greater);
    test("-0.4+0.8i", 10, 5, "-0.2393+0.719i", Greater, Less);
    test("2.0-2.0i", 10, 5, "0.2388-1.31i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-0.30615-1.19i", Less, Greater);
    test("2.5i", 10, 5, "1.19i", Equal, Less);
    test("-0.0-3.0i", 10, 5, "-1.2i", Equal, Less);
    test("Infinity+1.0i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity-1.0i", 10, 5, "-1.56i", Equal, Greater);
    test("2.0+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("8.0i", 10, 5, "1.44i", Equal, Less);
    test("-0.0+2.0i", 10, 5, "1.12i", Equal, Greater);
    test("2.0-0.0i", 10, 5, "0.5488+1.56i", Less, Less);
    test("0.5", 10, 5, "0.5488", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-0.5488", Greater, Equal);
    test("0.5i", 10, 5, "0.469i", Equal, Greater);
    test("-0.0-0.5i", 10, 5, "-0.469i", Equal, Less);
    test("1.25+0.75i", 10, 5, "0.5488+1.12i", Less, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "-0.781i", Equal, Greater);
}

#[test]
#[should_panic]
fn atanh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn atanh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atanh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atanh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn atanh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec(0, 10);
}

#[test]
#[should_panic]
fn atanh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn atanh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn atanh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec(10, 0);
}

#[test]
#[should_panic]
fn atanh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn atanh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.atanh_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn atanh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.atanh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.atanh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().atanh_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .atanh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).atanh_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(x) = -iatan(ix)
        let ix = ComplexBigExponentFloat {
            real: -&x.imaginary,
            imaginary: x.real.clone(),
        };
        let (y, o_im_alt, o_re_alt) = ix.atan_prec_round_ref(prec_im, prec_re, -rm_im, rm_re);
        let z_alt = ComplexBigExponentFloat {
            real: y.imaginary,
            imaginary: -y.real,
        };
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt.reverse(), o_im);
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real.le_abs(&1u32) {
        let (y, o) = x.real.atanh_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real == 0u32 && !x.imaginary.is_nan() {
        let (y, o) = x.imaginary.atan_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
        assert_eq!(z.real, 0u32);
        assert_eq!(o_re, Equal);
    }
}

#[test]
fn atanh_prec_round_properties() {
    complex_big_exponent_float_atanh_part_precs_and_rms_gen()
        .test_properties(atanh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn atanh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.atanh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.atanh_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().atanh_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.atanh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn atanh_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(atanh_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn atanh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.atanh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).atanh_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "f.fcE-10000000000000000000001i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.1E-10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000+f.fcE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.0E-10000000000000000000000+3.01E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-4.cE-10000000000000000000000+3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-4.cE-10000000000000000000000+3.01E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.0E-10000000000000000000000+3.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "7.cE-10000000000000000000001+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "8.0E-10000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001-0.c9i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001-0.c94i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "7.cE-10000000000000000000001-0.c94i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "8.0E-10000000000000000000001-0.c9i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001-0.c9i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "7.cE-20000000000000000000001+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "8.0E-20000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "7.cE-20000000000000000000001+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "8.0E-20000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "8.0E-20000000000000000000001+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.eE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.eE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.eE+18+0.c9i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-3.0E+18-0.c9i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.eE+18-0.c94i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-2.eE+18-0.c94i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-3.0E+18-0.c9i",
        Less,
        Greater,
    );
    test(
        "-1.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.eE+18-0.c9i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "5.cE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "6.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+0.c9i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Floor,
        Ceiling,
        "1.2E-10000000000000000000000+0.e58i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Ceiling,
        Floor,
        "1.3E-10000000000000000000000+0.e54i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Down,
        Up,
        "1.2E-10000000000000000000000+0.e58i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Up,
        Down,
        "1.3E-10000000000000000000000+0.e54i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.4i",
        Nearest,
        Nearest,
        "1.3E-10000000000000000000000+0.e58i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Floor,
        Ceiling,
        "1.2E-10000000000000000000000-0.e54i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Ceiling,
        Floor,
        "1.3E-10000000000000000000000-0.e58i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Down,
        Up,
        "1.2E-10000000000000000000000-0.e58i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Up,
        Down,
        "1.3E-10000000000000000000000-0.e54i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-1.4i",
        Nearest,
        Nearest,
        "1.3E-10000000000000000000000-0.e58i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "3.2E-10000000000000000000001+1.1b8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "3.4E-10000000000000000000001+1.1bi",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "3.2E-10000000000000000000001+1.1b8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "3.4E-10000000000000000000001+1.1bi",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "3.4E-10000000000000000000001+1.1b8i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.88+1.928i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.9+1.92i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.88+1.928i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.9+1.92i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "c.8E-10000000000000000000001+0.76ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "d.0E-10000000000000000000001+0.76ai",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "c.8E-10000000000000000000001+0.76ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "d.0E-10000000000000000000001+0.76ai",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "d.0E-10000000000000000000001+0.76ci",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.88+1.558E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.9+1.55E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.88+1.558E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.9+1.55E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9+1.558E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.928i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.928i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "-1.1E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "-1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        Down,
        Up,
        "-1.0E-10000000000000000000000+1.928i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        Up,
        Down,
        "-1.1E-10000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "-f.8E-10000000000000000000001+1.928i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "-1.0E-10000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "7.cE-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "8.0E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "7.cE-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "8.0E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "8.0E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-30000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-30000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-30000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-30000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-30000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-2.6E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-2.4E-10000000000000000000001+1.92i",
        Greater,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Down,
        Up,
        "-2.4E-10000000000000000000001+1.928i",
        Greater,
        Greater,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Up,
        Down,
        "-2.6E-10000000000000000000001+1.92i",
        Less,
        Less,
    );
    test(
        "-5.0E+10000000000000000000000+3.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-2.6E-10000000000000000000001+1.92i",
        Less,
        Less,
    );
    test("0.c+1.4i", Floor, Ceiling, "0.4+0.ff4i", Less, Greater);
    test("0.c+1.4i", Ceiling, Floor, "0.44+0.ffi", Greater, Less);
    test("0.c+1.4i", Down, Up, "0.4+0.ff4i", Less, Greater);
    test("0.c+1.4i", Up, Down, "0.44+0.ffi", Greater, Less);
    test(
        "0.c+1.4i",
        Nearest,
        Nearest,
        "0.44+0.ff4i",
        Greater,
        Greater,
    );
    test("1.e-2.2i", Floor, Ceiling, "0.38-1.4c8i", Less, Greater);
    test("1.e-2.2i", Ceiling, Floor, "0.3a-1.4di", Greater, Less);
    test("1.e-2.2i", Down, Up, "0.38-1.4di", Less, Less);
    test("1.e-2.2i", Up, Down, "0.3a-1.4c8i", Greater, Greater);
    test("1.e-2.2i", Nearest, Nearest, "0.38-1.4c8i", Less, Greater);
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Floor,
        Ceiling,
        "8.0E-13+0.c94i",
        Less,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Ceiling,
        Floor,
        "8.8E-13+0.c9i",
        Greater,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Down,
        Up,
        "8.0E-13+0.c94i",
        Less,
        Greater,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Up,
        Down,
        "8.8E-13+0.c9i",
        Greater,
        Less,
    );
    test(
        "0.000000000001+0.ffffffffffffffffffffffffi",
        Nearest,
        Nearest,
        "8.0E-13+0.c9i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.7+0.c94i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.74+0.c9i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.7+0.c94i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.74+0.c9i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.7+0.c9i",
        Less,
        Less,
    );
}
