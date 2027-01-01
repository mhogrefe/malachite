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
    complex_big_exponent_float_acos_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_acos_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.acos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acos_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.acos_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0+1.7315689188985570568161542170707i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0+1.731568918898557056816154217069i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0+1.7315689188985570568161542170707i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0+1.731568918898557056816154217069i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0+1.7315689188985570568161542170707i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.456125773025609328562767706456+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.4561257730256093285627677064577+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.456125773025609328562767706456+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.4561257730256093285627677064577+1.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.456125773025609328562767706456+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.4561253+1.7315689188985572i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.456127+1.7315689188985570i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.4561253+1.7315689188985572i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.456127+1.7315689188985570i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.4561253+1.7315689188985570i",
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
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "NaN-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity*i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "0.7852-Infinity*i",
        Less,
        Equal,
    );
    test(
        "Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity",
        10,
        5,
        Nearest,
        Floor,
        "3.141-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "2.3555+Infinity*i",
        Less,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.570", Less, Equal);
    test("1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "3.141", Less, Equal);
    test("1.0i", 10, 5, Nearest, Floor, "1.570-0.906i", Less, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "1.570+0.88i", Less, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.2383-1.06i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.2383+1.0i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "3.141-1.38i", Less, Less);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-1.38i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141-1.81i",
        Less,
        Less,
    );
    test("-2.0+1.0i", 10, 5, Nearest, Floor, "2.633-1.5i", Less, Less);
    test("2.0", 10, 5, Nearest, Floor, "-1.38i", Equal, Less);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.1191+0.50i",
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
    test("-0.5", 10, 5, Nearest, Floor, "2.094", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.93652-2.38i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.0918-0.844i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.8848-0.781i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.8164+1.69i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "2.3008+1.44i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.570-1.69i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+1.81i",
        Less,
        Less,
    );
    test(
        "Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.141+Infinity*i",
        Less,
        Equal,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570-Infinity*i",
        Less,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+Infinity*i",
        Less,
        Equal,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "2.3555-Infinity*i",
        Less,
        Equal,
    );
    test("8.0i", 10, 5, Nearest, Floor, "1.570-2.88i", Less, Less);
    test("-0.0+2.0i", 10, 5, Nearest, Floor, "1.570-1.5i", Less, Less);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "-1.38i", Equal, Less);
    test("0.5", 10, 5, Nearest, Floor, "1.047", Less, Equal);
    test("-0.5-0.0i", 10, 5, Nearest, Floor, "2.094", Less, Equal);
    test("0.5i", 10, 5, Nearest, Floor, "1.570-0.484i", Less, Less);
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+0.469i",
        Less,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "0.65918-1.06i",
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
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN-Infinity*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.570+0.88i",
        Less,
        Less,
    );
    test("1.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test(
        "Infinity+1.0i",
        20,
        20,
        Exact,
        Exact,
        "-Infinity*i",
        Equal,
        Equal,
    );
}

#[test]
fn test_acos_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.acos_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().acos_prec(prec_re, prec_im),
                x.acos_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0+2.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0+1.7315689188985570568161542170707i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.456125773025609328562767706456+2.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.4561253+1.7315689188985570i",
        Less,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+Infinity*i", Equal, Equal);
    test("Infinity", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity*i", Equal, Equal);
    test(
        "Infinity+Infinity*i",
        10,
        5,
        "0.7852-Infinity*i",
        Less,
        Equal,
    );
    test("Infinity+NaN*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("-Infinity", 10, 5, "3.141-Infinity*i", Less, Equal);
    test("-Infinity-0.0i", 10, 5, "3.141-Infinity*i", Less, Equal);
    test("-Infinity+1.0i", 10, 5, "3.141-Infinity*i", Less, Equal);
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        "2.3555+Infinity*i",
        Less,
        Equal,
    );
    test("0.0", 10, 5, "1.570", Less, Equal);
    test("-0.0", 10, 5, "1.570", Less, Equal);
    test("-0.0i", 10, 5, "1.570", Less, Equal);
    test("-0.0-0.0i", 10, 5, "1.570", Less, Equal);
    test("1.0", 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "3.141", Less, Equal);
    test("-1.0-0.0i", 10, 5, "3.141", Less, Equal);
    test("1.0i", 10, 5, "1.570-0.88i", Less, Greater);
    test("-1.0i", 10, 5, "1.570+0.88i", Less, Less);
    test("-1.0+1.0i", 10, 5, "2.2383-1.06i", Greater, Less);
    test("-1.0-1.0i", 10, 5, "2.2383+1.06i", Greater, Greater);
    test("-2.0", 10, 5, "3.141-1.31i", Less, Greater);
    test("-2.0-0.0i", 10, 5, "3.141-1.31i", Less, Greater);
    test("-3.0-0.0i", 10, 5, "3.141-1.8i", Less, Greater);
    test("-2.0+1.0i", 10, 5, "2.633-1.5i", Less, Less);
    test("2.0", 10, 5, "-1.31i", Equal, Greater);
    test("0.5-0.5i", 10, 5, "1.1191+0.531i", Greater, Greater);
    test("1.0e-30-1.0e-30i", 10, 5, "1.570+9.9e-31i", Less, Less);
    test("-0.5", 10, 5, "2.094", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.93652-2.25i", Less, Greater);
    test("0.6+0.8i", 10, 5, "1.0918-0.812i", Greater, Greater);
    test("-0.4+0.8i", 10, 5, "1.8848-0.781i", Less, Less);
    test("2.0-2.0i", 10, 5, "0.8164+1.8i", Less, Greater);
    test("-1.5-1.5i", 10, 5, "2.3008+1.44i", Less, Less);
    test("2.5i", 10, 5, "1.570-1.62i", Less, Greater);
    test("-0.0-3.0i", 10, 5, "1.570+1.81i", Less, Less);
    test("Infinity+1.0i", 10, 5, "-Infinity*i", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "3.141+Infinity*i", Less, Equal);
    test("2.0+Infinity*i", 10, 5, "1.570-Infinity*i", Less, Equal);
    test("-2.0-Infinity*i", 10, 5, "1.570+Infinity*i", Less, Equal);
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "2.3555-Infinity*i",
        Less,
        Equal,
    );
    test("8.0i", 10, 5, "1.570-2.75i", Less, Greater);
    test("-0.0+2.0i", 10, 5, "1.570-1.44i", Less, Greater);
    test("2.0-0.0i", 10, 5, "-1.31i", Equal, Greater);
    test("0.5", 10, 5, "1.047", Less, Equal);
    test("-0.5-0.0i", 10, 5, "2.094", Less, Equal);
    test("0.5i", 10, 5, "1.570-0.484i", Less, Less);
    test("-0.0-0.5i", 10, 5, "1.570+0.484i", Less, Greater);
    test("1.25+0.75i", 10, 5, "0.65918-1.06i", Greater, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "1.570+NaN*i", Less, Equal);
    test("NaN+Infinity*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "NaN-Infinity*i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "1.570+0.88i", Less, Less);
}

#[test]
#[should_panic]
fn acos_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acos_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acos_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acos_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acos_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec(0, 10);
}

#[test]
#[should_panic]
fn acos_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn acos_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn acos_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec(10, 0);
}

#[test]
#[should_panic]
fn acos_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn acos_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acos_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acos_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.acos_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acos_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acos_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .acos_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - the imaginary part is the negative of that of the inverse sine
    let (y, _, o_im_alt) = x.asin_prec_round_ref(prec_re, prec_im, Nearest, -rm_im);
    if z.imaginary.is_nan() {
        assert!(y.imaginary.is_nan());
    } else {
        assert_eq!(-y.imaginary, z.imaginary);
    }
    assert_eq!(o_im_alt.reverse(), o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real.le_abs(&1u32) {
        let (y, o) = x.real.acos_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
    if x.real == 0u32 && !x.imaginary.is_nan() {
        let (y, o) = x.imaginary.asinh_prec_round_ref(prec_im, -rm_im);
        assert_eq!(z.imaginary, -y);
        assert_eq!(o_im, o.reverse());
    }
}

#[test]
fn acos_prec_round_properties() {
    complex_big_exponent_float_acos_part_precs_and_rms_gen()
        .test_properties(acos_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acos_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.acos_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acos_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acos_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.acos_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acos_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(acos_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn acos_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acos_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acos_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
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
        "1.9-1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.008E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.9-1.008E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.a-1.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-f.fcE-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a-f.fcE-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.02E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "1.9+5.02E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "1.a+5.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-5000000000000000000001-1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-5000000000000000000000-1.008E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-5000000000000000000001-1.008E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-5000000000000000000000-1.0E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-1.0E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2-1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4-1.008E-5000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2-1.008E-5000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4-1.0E-5000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.2-1.0E-5000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001-1.008E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9-0.e18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a-0.e1ci",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "1.a-0.e18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "1.a+0.e18i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "1.9+0.e1ci",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.9-0.e18i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.a-0.e1ci",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "1.a-0.e18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.9-0.e1ci",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.eE-10000000000000000000000-0.b14i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "4.0E-10000000000000000000000-0.b18i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "3.eE-10000000000000000000000-0.b18i",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "4.0E-10000000000000000000000-0.b14i",
        Greater,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "4.0E-10000000000000000000000-0.b18i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "3.2-0.b14i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "3.4-0.b18i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "3.2-0.b18i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "3.4-0.b14i",
        Greater,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "3.2-0.b18i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "9.0E-10000000000000000000001-1.51i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "9.8E-10000000000000000000001-1.518i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "9.0E-10000000000000000000001-1.518i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "9.8E-10000000000000000000001-1.51i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "9.0E-10000000000000000000001-1.51i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "1.9-1.718i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "1.a-1.72i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "1.9-1.72i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "1.a-1.718i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "1.9-1.718i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-1.278E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-1.28E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-1.28E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-1.278E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.1-1.278E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "1.9-0.7b2i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "1.a-0.7b4i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "1.9-0.7b4i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "1.a-0.7b2i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "1.9-0.7b4i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "-5.deE+18i",
        Equal,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "-5.eE+18i",
        Equal,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "1.0E-10000000000000000000000-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "1.1E-10000000000000000000000-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "0.c8-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "0.d-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "0.d-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "0.c8-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-20000000000000000000000-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-20000000000000000000000-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-20000000000000000000000-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-20000000000000000000000-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.9-5.deE+18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.a-5.eE+18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "1.a-5.deE+18i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.9-5.eE+18i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "1.0+5.eE+18i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "1.1+5.deE+18i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+5.eE+18i",
        Less,
        Greater,
    );
    test("1.4+0.ci", Floor, Ceiling, "0.a8-1.08i", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "0.b-1.088i", Greater, Less);
    test("1.4+0.ci", Down, Up, "0.a8-1.088i", Less, Less);
    test("1.4+0.ci", Up, Down, "0.b-1.08i", Greater, Greater);
    test("1.4+0.ci", Nearest, Nearest, "0.a8-1.08i", Less, Greater);
    test("-2.2+1.ei", Floor, Ceiling, "2.6-1.bbi", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "2.8-1.bb8i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "2.6-1.bb8i", Less, Less);
    test("-2.2+1.ei", Up, Down, "2.8-1.bbi", Greater, Greater);
    test("-2.2+1.ei", Nearest, Nearest, "2.6-1.bb8i", Less, Less);
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Floor,
        Ceiling,
        "1.0E-6-f.fcE-7i",
        Less,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Ceiling,
        Floor,
        "1.1E-6-1.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Down,
        Up,
        "1.0E-6-1.0E-6i",
        Less,
        Less,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Up,
        Down,
        "1.1E-6-f.fcE-7i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffffffffffff+0.000000000001i",
        Nearest,
        Nearest,
        "1.0E-6-1.0E-6i",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Floor,
        Ceiling,
        "0.f8-0.c38i",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "1.0-0.c3ci",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.f8-0.c3ci",
        Less,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "1.0-0.c38i",
        Greater,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "1.0-0.c3ci",
        Greater,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn acos_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acos_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acos_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "1.2-0.87ci",
        Greater,
        Greater,
    );
    test("0.8+0.8i", 10, 5, Floor, Up, "1.1e-0.88i", Less, Less);
    test(
        "2.0+1.0i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8-1.78i",
        Less,
        Greater,
    );
    test("2.0+1.0i", 10, 5, Floor, Up, "0.81c-1.8i", Less, Less);
    test(
        "-0.8+2.0i",
        5,
        10,
        Nearest,
        Nearest,
        "1.d-1.77i",
        Greater,
        Greater,
    );
    test("-0.8+2.0i", 10, 5, Floor, Up, "1.ca8-1.8i", Less, Less);
    test(
        "-2.0-0.1i",
        5,
        10,
        Nearest,
        Nearest,
        "3.2+1.518i",
        Greater,
        Greater,
    );
    test("-2.0-0.1i", 10, 5, Floor, Up, "3.1b+1.6i", Less, Greater);
    // - a part is tiny, and close to a number with few bits
    test(
        "1.4+3.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "4.0E-20-0.b18i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-20i",
        10,
        5,
        Floor,
        Up,
        "3.ffE-20-0.b8i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-40i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-20-1.0E-20i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-40i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-21-1.1E-20i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "1.1-1.278E-20i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "1.0c-1.3E-20i",
        Less,
        Less,
    );
    test(
        "-1.4+3.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "3.2-0.b18i",
        Less,
        Less,
    );
    test("-1.4+3.0E-20i", 10, 5, Floor, Up, "3.24-0.b8i", Less, Less);
    test(
        "2.0-1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "9.0E-21+1.51i",
        Less,
        Less,
    );
    test(
        "2.0-1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "9.3cE-21+1.6i",
        Less,
        Greater,
    );
    test(
        "20.0+1.0E-20i",
        5,
        10,
        Nearest,
        Nearest,
        "8.0E-22-4.28i",
        Less,
        Greater,
    );
    test(
        "20.0+1.0E-20i",
        10,
        5,
        Floor,
        Up,
        "8.0E-22-4.4i",
        Less,
        Less,
    );
    // - the real part is close to a number with few bits, but not tiny
    test(
        "0.e0a94032dbea7cedbddd9da2fafad98556566b3a89f43eabd7+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "0.8-2.16E-100i",
        Less,
        Less,
    );
    test(
        "0.e0a94032dbea7cedbddd9da2fafad98556566b3a89f43eabd7+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "0.8-2.2E-100i",
        Less,
        Less,
    );
    // - the real part is tiny, but it is hard to tell on which side of a number with few bits it is
    test(
        "0.ffffffffffffffff80000000000000000aaaaaaaaaaaaaaaaa4fa4fa4fa5+1.0E-100i",
        5,
        10,
        Nearest,
        Nearest,
        "1.0E-8-1.0E-92i",
        Greater,
        Greater,
    );
    test(
        "0.ffffffffffffffff80000000000000000aaaaaaaaaaaaaaaaa4fa4fa4fa5+1.0E-100i",
        10,
        5,
        Floor,
        Up,
        "f.fcE-9-1.1E-92i",
        Less,
        Less,
    );
}
