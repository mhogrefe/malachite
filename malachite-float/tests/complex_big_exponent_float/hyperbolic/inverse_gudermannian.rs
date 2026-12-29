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
    complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_inverse_gudermannian_prec_round() {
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
        let (o_re_1, o_im_1) =
            z_1.inverse_gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.031-1.4461881650694916482864649354990i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "0.062-1.446188165069491648286464935501i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.031-1.446188165069491648286464935501i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "0.062-1.4461881650694916482864649354990i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "0.031-1.4461881650694916482864649354990i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.04302117617631373317238939970282-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.043021176176313733172389399702870-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.04302117617631373317238939970282-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.043021176176313733172389399702870-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.04302117617631373317238939970282-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.043021142-1.4461881650694914i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.0430212-1.4461881650694917i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.043021142-1.4461881650694917i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.0430212-1.4461881650694914i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.0430212-1.4461881650694917i",
        Greater,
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
    test("Infinity", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("1.0", 10, 5, Nearest, Floor, "1.227", Greater, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.227", Greater, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "-1.227", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "-1.227", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "0.844i", Equal, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "-0.88i", Equal, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6113+1.12i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.6113-1.19i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "-1.523+3.12i", Greater, Less);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.523+3.12i",
        Greater,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.1421+3.12i",
        Less,
        Less,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.67676+1.88i",
        Less,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "1.523+3.12i", Less, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.4541-0.562i",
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
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.52246", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0051651+1.56i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.4648+0.812i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.3018+0.75i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.2466-1.69i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.45264-1.56i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.38i", Equal, Less);
    test("-0.0-3.0i", 10, 5, Nearest, Floor, "-1.5i", Equal, Less);
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("2.0i", 10, 5, Nearest, Floor, "1.2i", Equal, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "1.2i", Equal, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.523+3.12i", Less, Less);
    test("-2.0i", 10, 5, Nearest, Floor, "-1.31i", Equal, Less);
    test("-0.0-2.0i", 10, 5, Nearest, Floor, "-1.31i", Equal, Less);
    test("4.75i", 10, 5, Nearest, Floor, "1.5i", Equal, Less);
    test("1.5i", 10, 5, Nearest, Floor, "1.12i", Equal, Less);
    test(
        "100.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.006821+1.5i",
        Greater,
        Less,
    );
    test(
        "5.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1379e-44-1.62i",
        Less,
        Less,
    );
    test(
        "-Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "4.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
        Less,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "-1.62i",
        Equal,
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_inverse_gudermannian_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.inverse_gudermannian_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().inverse_gudermannian_prec(prec_re, prec_im),
                x.inverse_gudermannian_prec_ref(prec_re, prec_im),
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
        "0.031-1.4461881650694916482864649354990i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.04302117617631373317238939970282-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.0430212-1.4461881650694917i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.227", Greater, Equal);
    test("1.0-0.0i", 10, 5, "1.227", Greater, Equal);
    test("-1.0", 10, 5, "-1.227", Less, Equal);
    test("-1.0-0.0i", 10, 5, "-1.227", Less, Equal);
    test("1.0i", 10, 5, "0.88i", Equal, Greater);
    test("-1.0i", 10, 5, "-0.88i", Equal, Less);
    test("-1.0+1.0i", 10, 5, "-0.6113+1.12i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "-0.6113-1.12i", Greater, Greater);
    test("-2.0", 10, 5, "-1.523+3.12i", Greater, Less);
    test("-2.0-0.0i", 10, 5, "-1.523+3.12i", Greater, Less);
    test("-3.0-0.0i", 10, 5, "-0.1421+3.12i", Less, Less);
    test("-2.0+1.0i", 10, 5, "-0.67676+1.94i", Less, Greater);
    test("2.0", 10, 5, "1.523+3.12i", Less, Less);
    test("0.5-0.5i", 10, 5, "0.4541-0.531i", Greater, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "-0.52246", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.0051651+1.62i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.4648+0.844i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "-0.3018+0.781i", Greater, Greater);
    test("2.0-2.0i", 10, 5, "0.2466-1.69i", Greater, Less);
    test("-1.5-1.5i", 10, 5, "-0.45264-1.56i", Less, Less);
    test("2.5i", 10, 5, "1.44i", Equal, Greater);
    test("-0.0-3.0i", 10, 5, "-1.5i", Equal, Less);
    test("Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("-Infinity+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("2.0i", 10, 5, "1.31i", Equal, Greater);
    test("-0.0+2.0i", 10, 5, "1.31i", Equal, Greater);
    test("2.0-0.0i", 10, 5, "1.523+3.12i", Less, Less);
    test("-2.0i", 10, 5, "-1.31i", Equal, Less);
    test("-0.0-2.0i", 10, 5, "-1.31i", Equal, Less);
    test("4.75i", 10, 5, "1.56i", Equal, Greater);
    test("1.5i", 10, 5, "1.12i", Equal, Less);
    test("100.0+5.0i", 10, 5, "-0.006821+1.56i", Greater, Greater);
    test("5.0-100.0i", 10, 5, "-7.1379e-44-1.56i", Less, Greater);
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("Infinity-Infinity*i", 10, 5, "-1.56i", Equal, Greater);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN*i", Equal, Equal);
    test("NaN+Infinity*i", 10, 5, "1.56i", Equal, Less);
    test("-Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec(10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn inverse_gudermannian_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.inverse_gudermannian_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) =
        z_1.inverse_gudermannian_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .inverse_gudermannian_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if !x.real.is_nan() && !x.imaginary.is_nan() && x.imaginary != 0u32 {
        // - f(-x) = -f(x)
        let (z_alt, o_re_alt, o_im_alt) =
            (-&x).inverse_gudermannian_prec_round(prec_re, prec_im, -rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&-&z)
        );
        assert_eq!(o_re_alt, o_re.reverse());
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the parts of the Gudermannian function are exchanged, if those of x are
    let y = ComplexBigExponentFloat {
        real: x.imaginary.clone(),
        imaginary: x.real.clone(),
    };
    let (y, o_im_alt, o_re_alt) = y.gudermannian_prec_round_ref(prec_im, prec_re, rm_im, rm_re);
    let z_alt = ComplexBigExponentFloat {
        real: y.imaginary,
        imaginary: y.real,
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    if x.real == 0u32 && !x.imaginary.is_nan() {
        // - agrees with the real function on the imaginary axis
        let (y, o) = x.imaginary.gudermannian_prec_round_ref(prec_im, rm_im);
        assert_eq!(z.imaginary, y);
        assert_eq!(o_im, o);
        assert_eq!(z.real, 0u32);
        assert_eq!(o_re, Equal);
    }
}

#[test]
fn inverse_gudermannian_prec_round_properties() {
    complex_big_exponent_float_inverse_gudermannian_part_precs_and_rms_gen()
        .test_properties(inverse_gudermannian_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn inverse_gudermannian_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.inverse_gudermannian_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.inverse_gudermannian_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().inverse_gudermannian_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.inverse_gudermannian_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn inverse_gudermannian_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2()
        .test_properties(inverse_gudermannian_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn inverse_gudermannian_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.inverse_gudermannian_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).inverse_gudermannian_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
            {o_im:?})",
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
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "4.cE-10000000000000000000000+7.02E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Down,
        Up,
        "4.cE-10000000000000000000000+7.02E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Up,
        Down,
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.eE-10000000000000000000000+7.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "4.0E-10000000000000000000000+6.feE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Down,
        Up,
        "3.eE-10000000000000000000000+7.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Up,
        Down,
        "4.0E-10000000000000000000000+6.feE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "4.0E-10000000000000000000000+7.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000002-2.ffE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000002-3.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000001-2.ffE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000001-3.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Floor,
        Ceiling,
        "3.0E-10000000000000000000000+1.008E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Ceiling,
        Floor,
        "3.2E-10000000000000000000000+1.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Down,
        Up,
        "3.0E-10000000000000000000000+1.008E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Up,
        Down,
        "3.2E-10000000000000000000000+1.0E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Nearest,
        Nearest,
        "3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.3+1.daE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.4+1.d98E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.3+1.daE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.4+1.d98E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.4+1.daE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.8+3.25i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.9+3.24i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.8+3.25i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.9+3.24i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.8+3.24i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.8-3.24i",
        Less,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.9-3.25i",
        Greater,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.8-3.25i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.9-3.24i",
        Greater,
        Greater,
    );
    test(
        "2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.8-3.24i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "4.4E-10000000000000000000001+1.4d8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "4.8E-10000000000000000000001+1.4di",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "4.4E-10000000000000000000001+1.4d8i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "4.8E-10000000000000000000001+1.4di",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "4.4E-10000000000000000000001+1.4d8i",
        Less,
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
    test("1.921fb54442d18", Floor, Ceiling, "26.0", Less, Equal);
    test("1.921fb54442d18", Ceiling, Floor, "28.0", Greater, Equal);
    test("1.921fb54442d18", Down, Up, "26.0", Less, Equal);
    test("1.921fb54442d18", Up, Down, "28.0", Greater, Equal);
    test("1.921fb54442d18", Nearest, Nearest, "26.0", Less, Equal);
    test(
        "1.921fb54442d19",
        Floor,
        Ceiling,
        "24.0+3.25i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d19",
        Ceiling,
        Floor,
        "26.0+3.24i",
        Greater,
        Less,
    );
    test("1.921fb54442d19", Down, Up, "24.0+3.25i", Less, Greater);
    test("1.921fb54442d19", Up, Down, "26.0+3.24i", Greater, Less);
    test(
        "1.921fb54442d19",
        Nearest,
        Nearest,
        "26.0+3.24i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Floor,
        Ceiling,
        "1c.0+1.928i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Ceiling,
        Floor,
        "1d.0+1.92i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Down,
        Up,
        "1c.0+1.928i",
        Less,
        Greater,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Up,
        Down,
        "1d.0+1.92i",
        Greater,
        Less,
    );
    test(
        "1.921fb54442d18+1.0E-10i",
        Nearest,
        Nearest,
        "1c.0+1.92i",
        Less,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Floor,
        Ceiling,
        "1.bE-7+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Ceiling,
        Floor,
        "1.cE-7+1.0E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Down,
        Up,
        "1.bE-7+1.008E-7i",
        Less,
        Greater,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Up,
        Down,
        "1.cE-7+1.0E-7i",
        Greater,
        Less,
    );
    test(
        "0.0000001bb67ae8584ca+0.0000001i",
        Nearest,
        Nearest,
        "1.cE-7+1.0E-7i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Floor,
        Ceiling,
        "e.0E-15+1.aci",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Ceiling,
        Floor,
        "e.8E-15+1.ab8i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Down,
        Up,
        "e.0E-15+1.aci",
        Less,
        Greater,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Up,
        Down,
        "e.8E-15+1.ab8i",
        Greater,
        Less,
    );
    test(
        "3.243f6a8885a3+3.0i",
        Nearest,
        Nearest,
        "e.0E-15+1.ab8i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E+3i",
        Floor,
        Ceiling,
        "b.8E-1478+1.928i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E+3i",
        Ceiling,
        Floor,
        "c.0E-1478+1.92i",
        Greater,
        Less,
    );
    test("2.0+1.0E+3i", Down, Up, "b.8E-1478+1.928i", Less, Greater);
    test("2.0+1.0E+3i", Up, Down, "c.0E-1478+1.92i", Greater, Less);
    test(
        "2.0+1.0E+3i",
        Nearest,
        Nearest,
        "c.0E-1478+1.92i",
        Greater,
        Less,
    );
    test(
        "-4.0-1.0E+4i",
        Floor,
        Ceiling,
        "1.1E-23637-1.92i",
        Less,
        Greater,
    );
    test(
        "-4.0-1.0E+4i",
        Ceiling,
        Floor,
        "1.2E-23637-1.928i",
        Greater,
        Less,
    );
    test("-4.0-1.0E+4i", Down, Up, "1.1E-23637-1.928i", Less, Less);
    test(
        "-4.0-1.0E+4i",
        Up,
        Down,
        "1.2E-23637-1.92i",
        Greater,
        Greater,
    );
    test(
        "-4.0-1.0E+4i",
        Nearest,
        Nearest,
        "1.2E-23637-1.92i",
        Greater,
        Greater,
    );
}
