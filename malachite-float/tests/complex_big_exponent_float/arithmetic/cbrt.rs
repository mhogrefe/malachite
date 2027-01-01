// Copyright © 2027 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Conjugate, Pow};
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::ComplexBigExponentFloat;
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::test_util::big_exponent_float::big_exponent_float_exponent_is_small;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_cbrt_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use malachite_q::Rational;
use malachite_q::gaussian_rational::GaussianRational;
use std::cmp::Ordering::{self, *};

#[test]
fn test_cbrt_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.cbrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().cbrt_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.cbrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "1.0-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-0.64969865742591569573148238620782i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-0.6496986574259156957314823862086i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-0.6496986574259156957314823862086i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-0.64969865742591569573148238620782i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-0.6496986574259156957314823862086i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.239088378872790172753809550126-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.2390883788727901727538095501280-1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.239088378872790172753809550126-1.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.2390883788727901727538095501280-0.50i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.239088378872790172753809550126-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.2390881-0.64969865742591559i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.239090-0.64969865742591570i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.2390881-0.64969865742591570i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.239090-0.64969865742591559i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.2390881-0.64969865742591570i",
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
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
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.50+0.844i", Equal, Less);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.50+0.844i",
        Equal,
        Less,
    );
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621+0.50i",
        Greater,
        Equal,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.86621-0.50i",
        Greater,
        Equal,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395+0.781i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.79395-0.812i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.62988+1.06i", Less, Less);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.62988+1.06i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.7207+1.19i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8203+1.0i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.2598", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.86035-0.234i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "1.0834e-10-2.9e-11i",
        Less,
        Less,
    );
    test(
        "-0.5",
        10,
        5,
        Nearest,
        Floor,
        "0.39697+0.656i",
        Greater,
        Less,
    );
    test("3.0+4.0i", 10, 5, Nearest, Floor, "1.629+0.50i", Less, Less);
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.96191+0.297i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.7539+0.594i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.3652-0.38i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.9082-0.938i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.176+0.656i", Greater, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.2-0.75i",
        Greater,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-8.0", 10, 5, Nearest, Floor, "1.0+1.69i", Equal, Less);
    test("-8.0-0.0i", 10, 5, Nearest, Floor, "1.0+1.69i", Equal, Less);
    test("8.0", 10, 5, Nearest, Floor, "2.0", Equal, Equal);
    test("8.0i", 10, 5, Nearest, Floor, "1.7324+1.0i", Greater, Equal);
    test("8.0", 20, 20, Exact, Exact, "2.0", Equal, Equal);
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("-2.0+2.0i", 20, 20, Exact, Exact, "1.0+1.0i", Equal, Equal);
    test("2.0+11.0i", 20, 20, Exact, Exact, "2.0+1.0i", Equal, Equal);
}

#[test]
fn test_cbrt_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.cbrt_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().cbrt_prec(prec_re, prec_im),
                x.cbrt_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-0.50i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-0.6496986574259156957314823862086i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.239088378872790172753809550126-0.50i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.2390881-0.64969865742591570i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "0.50+0.88i", Equal, Greater);
    test("-1.0-0.0i", 10, 5, "0.50+0.88i", Equal, Greater);
    test("1.0i", 10, 5, "0.86621+0.50i", Greater, Equal);
    test("-1.0i", 10, 5, "0.86621-0.50i", Greater, Equal);
    test("-1.0+1.0i", 10, 5, "0.79395+0.781i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "0.79395-0.781i", Greater, Greater);
    test("-2.0", 10, 5, "0.62988+1.06i", Less, Less);
    test("-2.0-0.0i", 10, 5, "0.62988+1.06i", Less, Less);
    test("-3.0-0.0i", 10, 5, "0.7207+1.2i", Less, Greater);
    test("-2.0+1.0i", 10, 5, "0.8203+1.0i", Less, Less);
    test("2.0", 10, 5, "1.2598", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.86035-0.234i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "1.0834e-10-2.9e-11i", Less, Less);
    test("-0.5", 10, 5, "0.39697+0.688i", Greater, Greater);
    test("3.0+4.0i", 10, 5, "1.629+0.531i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.96191+0.297i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "0.7539+0.594i", Less, Less);
    test("2.0-2.0i", 10, 5, "1.3652-0.359i", Less, Greater);
    test("-1.5-1.5i", 10, 5, "0.9082-0.906i", Less, Greater);
    test("2.5i", 10, 5, "1.176+0.688i", Greater, Greater);
    test("-0.0-3.0i", 10, 5, "1.2-0.719i", Greater, Greater);
    test("Infinity+1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "Infinity-Infinity*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity+Infinity*i", Equal, Equal);
    test(
        "-2.0-Infinity*i",
        10,
        5,
        "Infinity-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "Infinity+Infinity*i",
        Equal,
        Equal,
    );
    test("-8.0", 10, 5, "1.0+1.8i", Equal, Greater);
    test("-8.0-0.0i", 10, 5, "1.0+1.8i", Equal, Greater);
    test("8.0", 10, 5, "2.0", Equal, Equal);
    test("8.0i", 10, 5, "1.7324+1.0i", Greater, Equal);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn cbrt_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn cbrt_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn cbrt_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec(10, 0);
}

#[test]
#[should_panic]
fn cbrt_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn cbrt_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.cbrt_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.cbrt_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.cbrt_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().cbrt_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    // - agrees with the power
    let (z_alt, o_re_alt, o_im_alt) = x.pow_gaussian_rational_prec_round_ref_ref(
        &GaussianRational::from(Rational::from_unsigneds(1u32, 3)),
        prec_re,
        prec_im,
        rm_re,
        rm_im,
    );
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the 3rd root
    let (z_alt, o_re_alt, o_im_alt) = x.root_u_prec_round_ref(3, prec_re, prec_im, rm_re, rm_im);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.imaginary == 0u32 && x.real.is_finite() && x.real > 0u32 {
        // - agrees with the real function
        let (y, o) = x.real.cbrt_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if o_re == Equal
        && o_im == Equal
        && z.real.is_finite()
        && z.imaginary.is_finite()
        && big_exponent_float_exponent_is_small(&x.real)
        && big_exponent_float_exponent_is_small(&x.imaginary)
    {
        // - an exact root can be raised to the power of n
        assert_eq!(
            GaussianRational::try_from(&z).unwrap().pow(3u64),
            GaussianRational::try_from(&x).unwrap()
        );
    }
    if !x.imaginary.is_nan()
        && !z.imaginary.is_nan()
        && z.imaginary != 0u32
        && (x.imaginary != 0u32 || x.real > 0u32)
    {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .cbrt_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(z_alt, (&z).conjugate());
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
}

#[test]
fn cbrt_prec_round_properties() {
    complex_big_exponent_float_cbrt_part_precs_and_rms_gen()
        .test_properties(cbrt_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn cbrt_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.cbrt_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.cbrt_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().cbrt_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.cbrt_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn cbrt_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(cbrt_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn cbrt_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.cbrt_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).cbrt_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+5.56E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+5.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+5.56E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+5.54E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+5.56E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.88+0.dd8i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.8+0.ddci",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+1.bbi",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+1.bbi",
        Greater,
        Less,
    );
    test(
        "-8.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+1.bb8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.d8+0.8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.e+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.d8+0.8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.e+0.7fei",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.e+0.8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.cE-3333333333333333333334+1.d88E-3333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "7.0E-3333333333333333333334+1.d8E-3333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.cE-3333333333333333333334+1.d88E-3333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "7.0E-3333333333333333333334+1.d8E-3333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "7.0E-3333333333333333333334+1.d8E-3333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "6.4E-3333333333333333333334+2.1eE-13333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "6.8E-3333333333333333333334+2.1dE-13333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "6.4E-3333333333333333333334+2.1eE-13333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "6.8E-3333333333333333333334+2.1dE-13333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "6.4E-3333333333333333333334+2.1eE-13333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "2.8E+3333333333333333333333",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "2.aE+3333333333333333333333",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "2.8E+3333333333333333333333",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "2.aE+3333333333333333333333",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "2.8E+3333333333333333333333",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "1.4E+3333333333333333333333+2.2fE+3333333333333333333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "1.5E+3333333333333333333333+2.2eE+3333333333333333333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        Down,
        Up,
        "1.4E+3333333333333333333333+2.2fE+3333333333333333333333i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000",
        Up,
        Down,
        "1.5E+3333333333333333333333+2.2eE+3333333333333333333333i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "1.4E+3333333333333333333333+2.2fE+3333333333333333333333i",
        Less,
        Greater,
    );
    test(
        "1.b0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "3.0E+3333333333333333333333+9.7cE-6666666666666666666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "3.2E+3333333333333333333333+9.78E-6666666666666666666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "3.0E+3333333333333333333333+9.7cE-6666666666666666666668i",
        Less,
        Greater,
    );
    test(
        "1.b0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "3.2E+3333333333333333333333+9.78E-6666666666666666666668i",
        Greater,
        Less,
    );
    test(
        "1.b0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "3.0E+3333333333333333333333+9.7cE-6666666666666666666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.8E+3333333333333333333333+d.74E-16666666666666666666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.aE+3333333333333333333333+d.7E-16666666666666666666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.8E+3333333333333333333333+d.74E-16666666666666666666668i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.aE+3333333333333333333333+d.7E-16666666666666666666668i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.8E+3333333333333333333333+d.7E-16666666666666666666668i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.4E-3333333333333333333334+3.2dE-3333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.8E-3333333333333333333334+3.2cE-3333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.4E-3333333333333333333334+3.2dE-3333333333333333333334i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "5.8E-3333333333333333333334+3.2cE-3333333333333333333334i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.8E-3333333333333333333334+3.2dE-3333333333333333333334i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.0-1.55E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "8.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "2.2-1.558E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "8.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "2.0-1.558E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "8.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "2.2-1.55E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "8.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "2.0-1.558E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+8.0i",
        Floor,
        Ceiling,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+8.0i",
        Ceiling,
        Floor,
        "1.c+1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+8.0i",
        Down,
        Up,
        "1.b+1.008i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000+8.0i",
        Up,
        Down,
        "1.c+1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000+8.0i",
        Nearest,
        Nearest,
        "1.c+1.0i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Floor,
        Ceiling,
        "1.0+4.0E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Ceiling,
        Floor,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Down,
        Up,
        "1.0+4.0E-8i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Up,
        Down,
        "1.1+3.ffE-8i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffd0002+0.0000000bffffffffffffffci",
        Nearest,
        Nearest,
        "1.0+4.0E-8i",
        Less,
        Greater,
    );
}
