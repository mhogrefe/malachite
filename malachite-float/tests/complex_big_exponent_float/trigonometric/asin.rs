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
    complex_big_exponent_float_asin_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_asin_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.asin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().asin_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.asin_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.062-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "0.12-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.062-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "0.12-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "0.12-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.062-1.731568918898557056816154217069i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.12-1.7315689188985570568161542170707i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.062-1.7315689188985570568161542170707i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.12-1.731568918898557056816154217069i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.12-1.7315689188985570568161542170707i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.11467055376928729066855398518328-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.1146705537692872906685539851834-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.11467055376928729066855398518328-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.1146705537692872906685539851834-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.11467055376928729066855398518328-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.1146705-1.7315689188985570i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.11467063-1.7315689188985572i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.1146705-1.7315689188985572i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.11467063-1.7315689188985570i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.1146705-1.7315689188985570i",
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
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "1.570+Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.7852+Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+Infinity*i",
        Greater,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7852-Infinity*i",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.570", Greater, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.88i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.906i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6660+1.0i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6660-1.06i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.570+1.31i", Greater, Less);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+1.31i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570+1.8i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.06+1.44i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.570+1.31i", Less, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.4521-0.531i",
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
    test("-0.5", 10, 5, Nearest, Floor, "-0.5234", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.63379+2.25i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.47900+0.812i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.31396+0.75i",
        Greater,
        Less,
    );
    test("2.0-2.0i", 10, 5, Nearest, Floor, "0.7539-1.8i", Less, Less);
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7305-1.5i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.62i", Equal, Less);
    test("-0.0-3.0i", 10, 5, Nearest, Floor, "-1.88i", Equal, Less);
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.570-Infinity*i",
        Greater,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-0.7852+Infinity*i",
        Greater,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "2.75i", Equal, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "1.44i", Equal, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.570+1.31i", Less, Less);
    test("0.5", 10, 5, Nearest, Floor, "0.5234", Less, Equal);
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.5234",
        Greater,
        Equal,
    );
    test("0.5i", 10, 5, Nearest, Floor, "0.469i", Equal, Less);
    test("-0.0-0.5i", 10, 5, Nearest, Floor, "-0.484i", Equal, Less);
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.9121+1.0i",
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
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test("-0.0-1.0i", 10, 5, Nearest, Floor, "-0.906i", Equal, Less);
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity*i",
        20,
        20,
        Exact,
        Exact,
        "Infinity*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_asin_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.asin_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().asin_prec(prec_re, prec_im),
                x.asin_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "0.12-2.0i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "0.12-1.7315689188985570568161542170707i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.11467055376928729066855398518328-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.1146705-1.7315689188985570i",
        Less,
        Greater,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "1.570+Infinity*i", Less, Equal);
    test("Infinity-0.0i", 10, 5, "1.570+Infinity*i", Less, Equal);
    test("Infinity-2.0i", 10, 5, "1.570-Infinity*i", Less, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "0.7852+Infinity*i",
        Less,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity", 10, 5, "-1.570+Infinity*i", Greater, Equal);
    test("-Infinity-0.0i", 10, 5, "-1.570+Infinity*i", Greater, Equal);
    test("-Infinity+1.0i", 10, 5, "-1.570+Infinity*i", Greater, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "-0.7852-Infinity*i",
        Greater,
        Equal,
    );
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.570", Less, Equal);
    test("1.0-0.0i", 10, 5, "1.570", Less, Equal);
    test("-1.0", 10, 5, "-1.570", Greater, Equal);
    test("-1.0-0.0i", 10, 5, "-1.570", Greater, Equal);
    test("1.0i", 10, 5, "0.88i", Equal, Less);
    test("-1.0i", 10, 5, "-0.88i", Equal, Greater);
    test("-1.0+1.0i", 10, 5, "-0.6660+1.06i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "-0.6660-1.06i", Greater, Less);
    test("-2.0", 10, 5, "-1.570+1.31i", Greater, Less);
    test("-2.0-0.0i", 10, 5, "-1.570+1.31i", Greater, Less);
    test("-3.0-0.0i", 10, 5, "-1.570+1.8i", Greater, Less);
    test("-2.0+1.0i", 10, 5, "-1.06+1.5i", Greater, Greater);
    test("2.0", 10, 5, "1.570+1.31i", Less, Less);
    test("0.5-0.5i", 10, 5, "0.4521-0.531i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.5234", Greater, Equal);
    test("3.0+4.0i", 10, 5, "0.63379+2.25i", Less, Less);
    test("0.6+0.8i", 10, 5, "0.47900+0.812i", Less, Less);
    test("-0.4+0.8i", 10, 5, "-0.31396+0.781i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.7539-1.8i", Less, Less);
    test("-1.5-1.5i", 10, 5, "-0.7305-1.44i", Less, Greater);
    test("2.5i", 10, 5, "1.62i", Equal, Less);
    test("-0.0-3.0i", 10, 5, "-1.81i", Equal, Greater);
    test("Infinity+1.0i", 10, 5, "1.570+Infinity*i", Less, Equal);
    test("-Infinity-1.0i", 10, 5, "-1.570-Infinity*i", Greater, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "-Infinity*i", Equal, Equal);
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "-0.7852+Infinity*i",
        Greater,
        Equal,
    );
    test("8.0i", 10, 5, "2.75i", Equal, Less);
    test("-0.0+2.0i", 10, 5, "1.44i", Equal, Less);
    test("2.0-0.0i", 10, 5, "1.570+1.31i", Less, Less);
    test("0.5", 10, 5, "0.5234", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-0.5234", Greater, Equal);
    test("0.5i", 10, 5, "0.484i", Equal, Greater);
    test("-0.0-0.5i", 10, 5, "-0.484i", Equal, Less);
    test("1.25+0.75i", 10, 5, "0.9121+1.06i", Greater, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "-0.88i", Equal, Greater);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn asin_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn asin_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn asin_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec(10, 0);
}

#[test]
#[should_panic]
fn asin_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn asin_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.asin_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn asin_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.asin_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asin_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asin_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .asin_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) = (-&x).asin_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real.le_abs(&1u32) {
        let (y, o) = x.real.asin_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real == 0u32 && !x.imaginary.is_nan() {
        let (y, o) = x.imaginary.asinh_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
    }
}

#[test]
fn asin_prec_round_properties() {
    complex_big_exponent_float_asin_part_precs_and_rms_gen()
        .test_properties(asin_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn asin_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.asin_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.asin_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().asin_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.asin_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn asin_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(asin_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn asin_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asin_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).asin_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "2.eE-10000000000000000000000-5.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.0E-10000000000000000000000-5.02E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "2.eE-10000000000000000000000-5.02E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+1.008E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.a+1.008E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.9+1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.9+1.008E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.a+1.0E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.9+1.0E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.9+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.a+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-10000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-10000000000000000000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "b.0E-10000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "b.8E-10000000000000000000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-10000000000000000000001+0.e1ci",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "-b.8E-10000000000000000000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "-b.0E-10000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "-b.0E-10000000000000000000001-0.e1ci",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "-b.8E-10000000000000000000001-0.e18i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "-b.8E-10000000000000000000001-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "b.0E-20000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "b.8E-20000000000000000000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "b.0E-20000000000000000000001+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "b.8E-20000000000000000000001+0.e18i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "b.8E-20000000000000000000001+0.e1ci",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+0.b18i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+0.b14i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+0.b18i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+0.b14i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+0.b18i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-1.a+0.b18i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-1.9+0.b14i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-1.9+0.b18i",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-1.a+0.b14i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-1.9+0.b18i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+1.518i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+1.51i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+1.518i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+1.51i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+1.51i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "7.0E-10000000000000000000001+1.72i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "7.4E-10000000000000000000001+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "7.0E-10000000000000000000001+1.72i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "7.4E-10000000000000000000001+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "7.4E-10000000000000000000001+1.718i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.8+1.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.88+1.278E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.8+1.28E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.88+1.278E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.88+1.278E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "e.0E-10000000000000000000001+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "e.8E-10000000000000000000001+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "e.0E-10000000000000000000001+0.7b4i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "e.8E-10000000000000000000001+0.7b2i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "e.8E-10000000000000000000001+0.7b4i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "0.d+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-20000000000000000000001+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-20000000000000000000000+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "f.8E-20000000000000000000001+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.0E-20000000000000000000000+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+5.eE+18i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "0.88-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "0.9-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "0.88-5.eE+18i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "0.9-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "0.88-5.eE+18i",
        Less,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.e8+1.088i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.f+1.08i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.e8+1.088i", Less, Greater);
    test("1.4+0.ci", Up, Down, "0.f+1.08i", Greater, Less);
    test("1.4+0.ci", Nearest, Nearest, "0.e8+1.08i", Less, Less);
    test("-2.2+1.ei", Floor, Ceiling, "-0.d8+1.bb8i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "-0.d+1.bbi", Greater, Less);
    test("-2.2+1.ei", Down, Up, "-0.d+1.bb8i", Greater, Greater);
    test("-2.2+1.ei", Up, Down, "-0.d8+1.bbi", Less, Less);
    test(
        "-2.2+1.ei",
        Nearest,
        Nearest,
        "-0.d+1.bb8i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.9+1.0E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.a+f.fcE-7i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.9+1.0E-6i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.a+f.fcE-7i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.9+1.0E-6i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.9+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.98+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.9+0.c3ci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.98+0.c38i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.9+0.c3ci",
        Less,
        Greater,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn asin_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.asin_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).asin_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "0.74+0.87ci",
        Greater,
        Less,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "0.73c+0.88i", Less, Greater);
    test("2.0+1.0i", 5, 10, Nearest, Nearest, "1.1+1.78i", Less, Less);
    test("2.0+1.0i", 10, 5, Floor, Up, "1.1+1.8i", Less, Greater);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "-0.38+1.77i",
        Greater,
        Less,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "-0.38a+1.8i", Less, Greater);
    // - a part is tiny, and close to a number with few bits
    test(
        "1.0E-20+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-20+1.0E-20i",
        Greater,
        Less,
    );
    test(
        "1.0E-20+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-21+1.1E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-20+0.8i",
        5,
        10,
        Nearest,
        Nearest,
        "e.8E-21+0.7b4i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20+0.8i",
        10,
        5,
        Floor,
        Up,
        "e.4cE-21+0.7ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "7.4E-21+1.718i",
        Greater,
        Less,
    );
    test(
        "1.0E-20+2.0i",
        10,
        5,
        Floor,
        Up,
        "7.26E-21+1.8i",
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
        Greater,
        Greater,
    );
    test(
        "2.0E-40+3.0E-20i",
        10,
        5,
        Floor,
        Up,
        "1.ff8E-40+3.0E-20i",
        Less,
        Greater,
    );
    test(
        "1.8E-20+1.0E+20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.8E-40+38.2i",
        Greater,
        Less,
    );
    test(
        "1.8E-20+1.0E+20i",
        10,
        5,
        Floor,
        Up,
        "1.7f8E-40+3a.0i",
        Less,
        Greater,
    );
    // - the real part is close to a number with few bits, but not tiny
    test(
        "0.7abba1d12c17bfa1d92f0d93f60ded9992f45b4fcaf13cd58b+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8+1.238E-100i",
        Greater,
        Less,
    );
    test(
        "0.7abba1d12c17bfa1d92f0d93f60ded9992f45b4fcaf13cd58b+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.7fe+1.3E-100i",
        Less,
        Greater,
    );
    // - the imaginary part is close to a number with few bits, but not tiny
    test(
        "1.0E-100+0.8566807f31dcb651abc4abb0d7331125098518f0a1119e4efbi",
        5,
        10,
        Nearest,
        Nearest,
        "e.0E-101+0.8i",
        Less,
        Greater,
    );
    test(
        "1.0E-100+0.8566807f31dcb651abc4abb0d7331125098518f0a1119e4efbi",
        10,
        5,
        Floor,
        Up,
        "e.3E-101+0.8i",
        Less,
        Greater,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "0.00000000ffffffffffffffffd5555555555555555777777777+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8+1.0E-100i",
        Greater,
        Less,
    );
    test(
        "0.00000000ffffffffffffffffd5555555555555555777777777+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-9+1.1E-100i",
        Less,
        Greater,
    );
    // - the imaginary part is tiny, but it is hard to tell on which side of a number with few bits
    //   it is
    test(
        "1.0E-100-0.0000000100000000000000002aaaaaaaaaaaaaaaaccccccccdi",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-100-1.0E-8i",
        Greater,
        Greater,
    );
    test(
        "1.0E-100-0.0000000100000000000000002aaaaaaaaaaaaaaaaccccccccdi",
        10,
        5,
        Floor,
        Up,
        "f.fcE-101-1.1E-8i",
        Less,
        Less,
    );
}
