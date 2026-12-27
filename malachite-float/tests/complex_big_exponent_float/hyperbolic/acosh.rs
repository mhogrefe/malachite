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
    complex_big_exponent_float_acosh_part_precs_and_rms_gen,
    complex_big_exponent_float_part_precs_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_acosh_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.acosh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().acosh_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.acosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "1.0-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "2.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "1.0-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "2.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "1.0-1.456125773025609328562767706456i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "2.0-1.4561257730256093285627677064577i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "1.0-1.4561257730256093285627677064577i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "2.0-1.456125773025609328562767706456i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "2.0-1.456125773025609328562767706456i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "1.731568918898557056816154217069-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "1.7315689188985570568161542170707-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "1.731568918898557056816154217069-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "1.7315689188985570568161542170707-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "1.7315689188985570568161542170707-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "1.73157-1.4561257730256092i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "1.7315693-1.4561257730256094i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "1.73157-1.4561257730256094i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "1.7315693-1.4561257730256092i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "1.7315693-1.4561257730256094i",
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
        "Infinity+1.56i",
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
        "Infinity+0.781i",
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
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+3.12i",
        Equal,
        Less,
    );
    test(
        "-Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-2.38i",
        Equal,
        Less,
    );
    test("0.0", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("-0.0", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("-0.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "1.56i", Equal, Less);
    test("1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "3.12i", Equal, Less);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "3.12i", Equal, Less);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184+1.56i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184-1.62i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0605+2.12i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0605-2.25i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "1.316+3.12i", Less, Less);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.316+3.12i",
        Less,
        Less,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.7637+3.12i",
        Greater,
        Less,
    );
    test("-2.0+1.0i", 10, 5, Nearest, Floor, "1.47+2.62i", Less, Less);
    test("2.0", 10, 5, Nearest, Floor, "1.316", Less, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.53027-1.12i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "9.984e-31-1.62i",
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "2.0i", Equal, Less);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.305+0.906i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.8203+1.06i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.77441+1.88i",
        Less,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.734-0.844i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "1.449-2.38i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "1.6465+1.56i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.8184-1.62i",
        Less,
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
        "Infinity-3.25i",
        Equal,
        Less,
    );
    test(
        "2.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.56i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.62i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+2.25i",
        Equal,
        Less,
    );
    test("8.0i", 10, 5, Nearest, Floor, "2.7773+1.56i", Greater, Less);
    test(
        "-0.0+2.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.4434+1.56i",
        Less,
        Less,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.316", Less, Equal);
    test("0.5", 10, 5, Nearest, Floor, "1.0i", Equal, Less);
    test("-0.5-0.0i", 10, 5, Nearest, Floor, "2.0i", Equal, Less);
    test("0.5i", 10, 5, Nearest, Floor, "0.4814+1.56i", Greater, Less);
    test(
        "-0.0-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.4814-1.62i",
        Greater,
        Less,
    );
    test(
        "1.25+0.75i",
        10,
        5,
        Nearest,
        Floor,
        "1.03+0.656i",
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
    test(
        "-0.0+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+1.56i",
        Equal,
        Less,
    );
    test(
        "NaN+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+NaN*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.88184-1.62i",
        Greater,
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
        "Infinity",
        Equal,
        Equal,
    );
}

#[test]
fn test_acosh_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.acosh_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().acosh_prec(prec_re, prec_im),
                x.acosh_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "2.0-1.0i", Greater, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "2.0-1.456125773025609328562767706456i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "1.7315689188985570568161542170707-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "1.7315693-1.4561257730256094i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "Infinity+0.781i", Equal, Less);
    test("Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity-0.0i", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity+1.0i", 10, 5, "Infinity+3.12i", Equal, Less);
    test("-Infinity-Infinity*i", 10, 5, "Infinity-2.38i", Equal, Less);
    test("0.0", 10, 5, "1.56i", Equal, Less);
    test("-0.0", 10, 5, "1.56i", Equal, Less);
    test("-0.0i", 10, 5, "1.56i", Equal, Less);
    test("-0.0-0.0i", 10, 5, "1.56i", Equal, Less);
    test("1.0", 10, 5, "0.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-1.0", 10, 5, "3.12i", Equal, Less);
    test("-1.0-0.0i", 10, 5, "3.12i", Equal, Less);
    test("1.0i", 10, 5, "0.88184+1.56i", Greater, Less);
    test("-1.0i", 10, 5, "0.88184-1.56i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "1.0605+2.25i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "1.0605-2.25i", Less, Less);
    test("-2.0", 10, 5, "1.316+3.12i", Less, Less);
    test("-2.0-0.0i", 10, 5, "1.316+3.12i", Less, Less);
    test("-3.0-0.0i", 10, 5, "1.7637+3.12i", Greater, Less);
    test("-2.0+1.0i", 10, 5, "1.47+2.62i", Less, Less);
    test("2.0", 10, 5, "1.316", Less, Equal);
    test("0.5-0.5i", 10, 5, "0.53027-1.12i", Less, Less);
    test("1.0e-30-1.0e-30i", 10, 5, "9.984e-31-1.56i", Less, Greater);
    test("-0.5", 10, 5, "2.12i", Equal, Greater);
    test("3.0+4.0i", 10, 5, "2.305+0.938i", Less, Greater);
    test("0.6+0.8i", 10, 5, "0.8203+1.06i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.77441+1.88i", Less, Less);
    test("2.0-2.0i", 10, 5, "1.734-0.812i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "1.449-2.25i", Less, Greater);
    test("2.5i", 10, 5, "1.6465+1.56i", Less, Less);
    test("-0.0-3.0i", 10, 5, "1.8184-1.56i", Less, Greater);
    test("Infinity+1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "Infinity-3.12i", Equal, Greater);
    test("2.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "Infinity-1.56i", Equal, Greater);
    test(
        "-Infinity+Infinity*i",
        10,
        5,
        "Infinity+2.38i",
        Equal,
        Greater,
    );
    test("8.0i", 10, 5, "2.7773+1.56i", Greater, Less);
    test("-0.0+2.0i", 10, 5, "1.4434+1.56i", Less, Less);
    test("2.0-0.0i", 10, 5, "1.316", Less, Equal);
    test("0.5", 10, 5, "1.06i", Equal, Greater);
    test("-0.5-0.0i", 10, 5, "2.12i", Equal, Greater);
    test("0.5i", 10, 5, "0.4814+1.56i", Greater, Less);
    test("-0.0-0.5i", 10, 5, "0.4814-1.56i", Greater, Greater);
    test("1.25+0.75i", 10, 5, "1.03+0.656i", Less, Less);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0+NaN*i", 10, 5, "NaN+1.56i", Equal, Less);
    test("NaN+Infinity*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-Infinity+NaN*i", 10, 5, "Infinity+NaN*i", Equal, Equal);
    test("-0.0-1.0i", 10, 5, "0.88184-1.56i", Greater, Greater);
}

#[test]
#[should_panic]
fn acosh_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn acosh_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acosh_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acosh_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn acosh_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec(0, 10);
}

#[test]
#[should_panic]
fn acosh_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn acosh_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn acosh_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec(10, 0);
}

#[test]
#[should_panic]
fn acosh_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn acosh_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.acosh_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn acosh_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.acosh_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acosh_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acosh_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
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
            .acosh_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    // - f(x) is i or -i times the inverse cosine of x
    let (z_alt, o_re_alt, o_im_alt) = if x.imaginary < 0u32 {
        let (y, o_re_alt, o_im_alt) = x.acos_prec_round_ref(prec_im, prec_re, -rm_im, rm_re);
        (
            ComplexBigExponentFloat {
                real: y.imaginary,
                imaginary: -y.real,
            },
            o_im_alt,
            o_re_alt.reverse(),
        )
    } else {
        let (y, o_re_alt, o_im_alt) = x.acos_prec_round_ref(prec_im, prec_re, rm_im, -rm_re);
        (
            ComplexBigExponentFloat {
                real: -y.imaginary,
                imaginary: y.real,
            },
            o_im_alt.reverse(),
            o_re_alt,
        )
    };
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
    // - agrees with the functions of a `BigExponentFloat` on the axes
    if x.imaginary == 0u32 && x.real >= 1u32 {
        let (y, o) = x.real.acosh_prec_round_ref(prec_re, rm_re);
        assert_eq!(z.real, y);
        assert_eq!(o_re, o);
        assert_eq!(z.imaginary, 0u32);
        assert_eq!(o_im, Equal);
    }
}

#[test]
fn acosh_prec_round_properties() {
    complex_big_exponent_float_acosh_part_precs_and_rms_gen()
        .test_properties(acosh_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn acosh_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.acosh_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.acosh_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().acosh_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.acosh_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn acosh_prec_properties() {
    complex_big_exponent_float_part_precs_gen().test_properties(acosh_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn acosh_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.acosh_prec_round(5, 10, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).acosh_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, {o_im:?})",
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
        "1.928i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "1.928i",
        Equal,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.92i",
        Equal,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-20000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-20000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Down,
        Up,
        "1.0E-20000000000000000000000+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Up,
        Down,
        "1.1E-20000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-20000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-20000000000000000000000+1.92i",
        Less,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000001+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.92i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.0E-10000000000000000000000-1.92i",
        Less,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.4E-10000000000000000000000-1.928i",
        Greater,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Down,
        Up,
        "5.0E-10000000000000000000000-1.928i",
        Less,
        Less,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Up,
        Down,
        "5.4E-10000000000000000000000-1.92i",
        Greater,
        Greater,
    );
    test(
        "3.0E-10000000000000000000000-5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.0E-10000000000000000000000-1.92i",
        Less,
        Greater,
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
        "1.0E-5000000000000000000000+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-5000000000000000000000+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-5000000000000000000000+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+3.24i",
        Less,
        Less,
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
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.e+1.92i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Floor,
        Ceiling,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Ceiling,
        Floor,
        "0.e8-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Down,
        Up,
        "0.e-1.928i",
        Less,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Up,
        Down,
        "0.e8-1.92i",
        Greater,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000-1.0i",
        Nearest,
        Nearest,
        "0.e-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Down,
        Up,
        "0.e+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Up,
        Down,
        "0.e8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-20000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "0.e+1.92i",
        Less,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.b+4.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.b8+3.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.b+4.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.b8+3.ffE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.b+4.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.b+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.b8+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Down,
        Up,
        "0.b+3.25i",
        Less,
        Greater,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Up,
        Down,
        "0.b8+3.24i",
        Greater,
        Less,
    );
    test(
        "-1.4+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.b+3.24i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.5+9.4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.6+9.3cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.5+9.4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.6+9.3cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.5+9.3cE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Floor,
        Ceiling,
        "1.7+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Ceiling,
        Floor,
        "1.8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Down,
        Up,
        "1.7+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Up,
        Down,
        "1.8+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+2.0i",
        Nearest,
        Nearest,
        "1.7+1.92i",
        Less,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2E-10000000000000000000000+1.0c8i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.3E-10000000000000000000000+1.0ci",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.2E-10000000000000000000000+1.0c8i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.3E-10000000000000000000000+1.0ci",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2E-10000000000000000000000+1.0ci",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Floor,
        Ceiling,
        "0.78+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Ceiling,
        Floor,
        "0.7c+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Down,
        Up,
        "0.78+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Up,
        Down,
        "0.7c+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+0.8i",
        Nearest,
        Nearest,
        "0.7c+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000",
        Floor,
        Ceiling,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Ceiling,
        Floor,
        "6.0E+18",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Down,
        Up,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Up,
        Down,
        "6.0E+18",
        Greater,
        Equal,
    );
    test(
        "1.0E+10000000000000000000000",
        Nearest,
        Nearest,
        "5.cE+18",
        Less,
        Equal,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.928i",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.928i",
        Less,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "5.cE+18+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "6.0E+18+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Down,
        Up,
        "5.cE+18+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Up,
        Down,
        "6.0E+18+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "5.cE+18+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.928i",
        Greater,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.928i",
        Less,
        Less,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "1.0-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+0.c9i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+0.c9i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+1.008E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+1.0E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+1.0E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+1.92i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.078i",
        Less,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.08i",
        Greater,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.08i",
        Less,
        Less,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.078i",
        Greater,
        Greater,
    );
    test(
        "3.0E+10000000000000000000000-5.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.08i",
        Less,
        Less,
    );
    test("1.4+0.ci", Floor, Ceiling, "1.0+0.a8ci", Less, Greater);
    test("1.4+0.ci", Ceiling, Floor, "1.1+0.a88i", Greater, Less);
    test("1.4+0.ci", Down, Up, "1.0+0.a8ci", Less, Greater);
    test("1.4+0.ci", Up, Down, "1.1+0.a88i", Greater, Less);
    test("1.4+0.ci", Nearest, Nearest, "1.1+0.a8ci", Greater, Greater);
    test("-2.2+1.ei", Floor, Ceiling, "1.b+2.64i", Less, Greater);
    test("-2.2+1.ei", Ceiling, Floor, "1.c+2.63i", Greater, Less);
    test("-2.2+1.ei", Down, Up, "1.b+2.64i", Less, Greater);
    test("-2.2+1.ei", Up, Down, "1.c+2.63i", Greater, Less);
    test("-2.2+1.ei", Nearest, Nearest, "1.c+2.63i", Greater, Less);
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
        "0.c+0.ffci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Ceiling,
        Floor,
        "0.c8+0.ff8i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Down,
        Up,
        "0.c+0.ffci",
        Less,
        Greater,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Up,
        Down,
        "0.c8+0.ff8i",
        Greater,
        Less,
    );
    test(
        "0.b504f333f9de6484+0.b504f333f9de6484i",
        Nearest,
        Nearest,
        "0.c+0.ffci",
        Less,
        Greater,
    );
}
