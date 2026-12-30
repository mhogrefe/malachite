// Copyright © 2026 Mikhail Hogrefe
//
// This file is part of Malachite.
//
// Malachite is free software: you can redistribute it and/or modify it under the terms of the GNU
// Lesser General Public License (LGPL) as published by the Free Software Foundation; either version
// 3 of the License, or (at your option) any later version. See <https://www.gnu.org/licenses/>.

use core::str::FromStr;
use malachite_base::num::arithmetic::traits::{Abs, AbsAssign, Conjugate};
use malachite_base::num::basic::traits::One;
use malachite_base::num::conversion::traits::{FromStringBase, ToStringBase};
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::complex_big_exponent_float::ComparableComplexBigExponentFloatRef;
use malachite_float::complex_big_exponent_float::gamma::digamma::complex_digamma_bracket;
use malachite_float::test_util::generators::{
    complex_big_exponent_float_digamma_part_precs_and_rms_gen,
    complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1,
    complex_big_exponent_float_part_precs_gen_var_2,
};
use malachite_float::{BigExponentFloat, ComplexBigExponentFloat};
use std::cmp::Ordering::{self, *};

#[test]
fn test_digamma_prec_round() {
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
        let (o_re_1, o_im_1) = z_1.digamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().digamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.digamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "0.50-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.50-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "1.0-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.50-1.6327557024951342255296036948079i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "1.0-1.632755702495134225529603694810i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.50-1.632755702495134225529603694810i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "1.0-1.6327557024951342255296036948079i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0-1.6327557024951342255296036948079i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.9961611898555134876072345964839-1.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.99616118985551348760723459648469-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.9961611898555134876072345964839-2.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.99616118985551348760723459648469-1.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.99616118985551348760723459648469-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.9961605-1.6327557024951340i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.99616146-1.6327557024951342i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.9961605-1.6327557024951342i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.99616146-1.6327557024951340i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.99616146-1.6327557024951342i",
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
        "NaN+NaN*i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "-0.57715", Greater, Equal);
    test(
        "1.0-0.0i", 10, 5, Nearest, Floor, "-0.57715", Greater, Equal,
    );
    test("-1.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("1.0i", 10, 5, Nearest, Floor, "0.094604+2.0i", Less, Less);
    test("-1.0i", 10, 5, Nearest, Floor, "0.094604-2.12i", Less, Less);
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.59473+2.5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.59473-2.62i",
        Greater,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.99512+2.75i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.4229", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816-1.5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "-5.0075e29-5.15e29i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.03650", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.551+1.0i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.25928+1.38i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.2231+2.38i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.91504-0.938i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.9180-2.62i",
        Less,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "0.9297+1.8i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1074-1.8i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0i", 10, 5, Nearest, Floor, "0.7148+1.81i", Greater, Less);
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.7148-1.88i",
        Greater,
        Less,
    );
    test("0.5+3.0i", 10, 5, Nearest, Floor, "1.09+1.56i", Less, Less);
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.148-1.94i",
        Greater,
        Less,
    );
    test(
        "1.0+0.0i", 10, 5, Nearest, Floor, "-0.57715", Greater, Equal,
    );
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.02362",
        Less,
        Equal,
    );
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.006866",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.008270",
        Less,
        Equal,
    );
    test("2.0-0.0i", 10, 5, Nearest, Floor, "0.4229", Greater, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.92285+3.82e-11i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.4229+9.66e9i",
        Greater,
        Less,
    );
    test(
        "-7.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-0.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.03650",
        Greater,
        Equal,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.03650",
        Greater,
        Equal,
    );
    test("-1.5+0.0i", 10, 5, Nearest, Floor, "0.703", Less, Equal);
    test("-1.625+0.0i", 10, 5, Nearest, Floor, "-0.5391", Less, Equal);
    test("-2.25-0.0i", 10, 5, Nearest, Floor, "4.156", Less, Equal);
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9590",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.453+2.62i",
        Less,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.3945+0.133i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "5.797+2.0i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.406+1.44i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "5.406-0.469i",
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
        "Infinity-1.62i",
        Equal,
        Less,
    );
    test(
        "Infinity-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
        "Infinity+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity",
        Equal,
        Equal,
    );
    test(
        "-2.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-7.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-10.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.453-2.75i",
        Less,
        Less,
    );
    test(
        "4.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.56i",
        Equal,
        Less,
    );
    test(
        "-Infinity-4.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-Infinity+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("3.0-0.0i", 10, 5, Nearest, Floor, "0.92285", Greater, Equal);
    test("20.0-0.0i", 10, 5, Nearest, Floor, "2.969", Less, Equal);
    test(
        "0.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.2266",
        Greater,
        Equal,
    );
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
}

#[test]
fn test_digamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.digamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().digamma_prec(prec_re, prec_im),
                x.digamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0-2.0i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0-1.6327557024951342255296036948079i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.99616118985551348760723459648469-2.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.99616146-1.6327557024951342i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0", 10, 5, "-0.57715", Greater, Equal);
    test("1.0-0.0i", 10, 5, "-0.57715", Greater, Equal);
    test("-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0i", 10, 5, "0.094604+2.12i", Less, Greater);
    test("-1.0i", 10, 5, "0.094604-2.12i", Less, Less);
    test("-1.0+1.0i", 10, 5, "0.59473+2.62i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "0.59473-2.62i", Greater, Less);
    test("-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.99512+2.75i", Greater, Less);
    test("2.0", 10, 5, "0.4229", Greater, Equal);
    test("0.5-0.5i", 10, 5, "-0.86816-1.44i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "-5.0075e29-4.95e29i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "0.03650", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.551+1.0i", Greater, Less);
    test("0.6+0.8i", 10, 5, "-0.25928+1.38i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.2231+2.38i", Greater, Less);
    test("2.0-2.0i", 10, 5, "0.91504-0.906i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "0.9180-2.5i", Less, Greater);
    test("2.5i", 10, 5, "0.9297+1.8i", Less, Less);
    test("-0.0-3.0i", 10, 5, "1.1074-1.8i", Less, Less);
    test("Infinity+1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "Infinity-1.56i", Equal, Greater);
    test("-Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 5, "0.7148+1.81i", Greater, Less);
    test("-2.0i", 10, 5, "0.7148-1.81i", Greater, Greater);
    test("0.5+3.0i", 10, 5, "1.09+1.56i", Less, Less);
    test("-0.5-3.0i", 10, 5, "1.148-1.88i", Greater, Greater);
    test("1.0+0.0i", 10, 5, "-0.57715", Greater, Equal);
    test("1.4375-0.0i", 10, 5, "-0.02362", Less, Equal);
    test("1.46875-0.0i", 10, 5, "0.006866", Greater, Equal);
    test("1.453125+0.0i", 10, 5, "-0.008270", Less, Equal);
    test("2.0-0.0i", 10, 5, "0.4229", Greater, Equal);
    test("3.0+1.0e-10i", 10, 5, "0.92285+4.00e-11i", Greater, Greater);
    test("-1.0+1.0e-10i", 10, 5, "0.4229+1.02e10i", Greater, Greater);
    test("-7.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "0.03650", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "0.03650", Greater, Equal);
    test("-1.5+0.0i", 10, 5, "0.703", Less, Equal);
    test("-1.625+0.0i", 10, 5, "-0.5391", Less, Equal);
    test("-2.25-0.0i", 10, 5, "4.156", Less, Equal);
    test("-2.75+0.0i", 10, 5, "-1.9590", Greater, Equal);
    test("-10.0+5.0i", 10, 5, "2.453+2.75i", Less, Greater);
    test("30.0+4.0i", 10, 5, "3.3945+0.133i", Greater, Less);
    test("-30.25+0.125i", 10, 5, "5.797+2.0i", Less, Less);
    test("4.0+30.0i", 10, 5, "3.406+1.44i", Less, Less);
    test("200.0-100.0i", 10, 5, "5.406-0.469i", Less, Less);
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "Infinity-1.56i", Equal, Greater);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-4.0i", 10, 5, "Infinity", Equal, Equal);
    test("-2.0+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-7.0+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-10.0-5.0i", 10, 5, "2.453-2.75i", Less, Less);
    test("4.0+Infinity*i", 10, 5, "Infinity+1.56i", Equal, Less);
    test("-Infinity-4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", 10, 5, "0.92285", Greater, Equal);
    test("20.0-0.0i", 10, 5, "2.969", Less, Equal);
    test("0.25-0.0i", 10, 5, "-4.2266", Greater, Equal);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec(10, 0);
}

#[test]
#[should_panic]
fn digamma_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn digamma_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.digamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.digamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().digamma_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.imaginary.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .digamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - the real part agrees with the real function on the real axis
        let (y, o) = x.real.digamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real.is_nan(), y.is_nan());
        assert_eq!(z.imaginary.is_nan(), y.is_nan());
        if !y.is_nan() {
            assert_eq!(z.real, y);
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
}

#[test]
fn digamma_prec_round_properties() {
    complex_big_exponent_float_digamma_part_precs_and_rms_gen()
        .test_properties(digamma_prec_round_helper);
    complex_big_exponent_float_digamma_part_precs_and_rms_gen_var_1()
        .test_properties(digamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.digamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.digamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().digamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.digamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn digamma_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(digamma_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn digamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.digamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite can't compute the function of extremely large numbers, or of numbers that are
        // extremely close to a pole other than 0.
        if !s.contains("E+")
            && !s.starts_with("-1.0+")
            && !s.starts_with("-2.0+")
            && !s.starts_with("-3.0-")
        {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).digamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
                {o_im:?})",
                ComplexBigExponentFloat::from_string_base(16, s).unwrap()
            );
        }
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test(
        "1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "-1.1E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Down,
        Up,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Up,
        Down,
        "-1.1E+10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "-1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Down,
        Up,
        "f.8E+9999999999999999999999",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        Down,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "1.0E+10000000000000000000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.98+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.9+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.9+1.008E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.98+1.0E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.9+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.98-1.0E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.9-1.008E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.9-1.008E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.98-1.0E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.9-1.0E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-8.8E+9999999999999999999999+8.04E+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-8.0E+9999999999999999999999+8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-8.0E+9999999999999999999999+8.04E+9999999999999999999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-8.8E+9999999999999999999999+8.0E+9999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-8.0E+9999999999999999999999+8.0E+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.6E+9999999999999999999999+2.5bE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.7E+9999999999999999999999+2.5aE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Down,
        Up,
        "1.6E+9999999999999999999999+2.5bE+9999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Up,
        Down,
        "1.7E+9999999999999999999999+2.5aE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+5.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.7E+9999999999999999999999+2.5aE+9999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000000000000000000+1.0E-5000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E+4000000000000000000000+1.0E+3000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000000000000000000+1.0E-5000000000000000000000i",
        Ceiling,
        Floor,
        "-f.8E+3999999999999999999999+f.fcE+2999999999999999999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000000000000000000+1.0E-5000000000000000000000i",
        Down,
        Up,
        "-f.8E+3999999999999999999999+1.0E+3000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000000000000000000+1.0E-5000000000000000000000i",
        Up,
        Down,
        "-1.0E+4000000000000000000000+f.fcE+2999999999999999999999i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000000000000000000+1.0E-5000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E+4000000000000000000000+1.0E+3000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-1.0E-4000000000000000000000i",
        Floor,
        Ceiling,
        "-1.0E+3000000000000000000000-f.fcE+3999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-1.0E-4000000000000000000000i",
        Ceiling,
        Floor,
        "-f.8E+2999999999999999999999-1.0E+4000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000-1.0E-4000000000000000000000i",
        Down,
        Up,
        "-f.8E+2999999999999999999999-1.0E+4000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000-1.0E-4000000000000000000000i",
        Up,
        Down,
        "-1.0E+3000000000000000000000-f.fcE+3999999999999999999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-1.0E-4000000000000000000000i",
        Nearest,
        Nearest,
        "-1.0E+3000000000000000000000-1.0E+4000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.98+1.a58E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.9+1.a5E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.9+1.a58E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.98+1.a5E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.9+1.a5E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.09+8.fE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.098+8.ecE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.09+8.fE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.098+8.ecE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.098+8.fE-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-2.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.1-9.88E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-2.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.2-9.8cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-2.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.1-9.8cE-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-2.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.2-9.88E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-2.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2-9.8cE-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.e8+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.f+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.e8+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.f+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.f+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.4-1.0E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.5-1.008E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.4-1.008E+10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-3.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.5-1.0E+10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.4-1.0E+10000000000000000000000i",
        Less,
        Greater,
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
        "1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+1.92i",
        Less,
        Less,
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
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+2.5ci",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+2.5bi",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+2.5ci",
        Less,
        Greater,
    );
    test(
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+2.5bi",
        Greater,
        Less,
    );
    test(
        "-1.0E+10000000000000000000000+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+2.5bi",
        Less,
        Less,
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
        "1.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-3.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-3.01E-20000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-3.01E-20000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-3.0E-20000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000-3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-3.0E-20000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+9999999999999999999990i",
        Floor,
        Ceiling,
        "5.cE+18+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+9999999999999999999990i",
        Ceiling,
        Floor,
        "6.0E+18+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+9999999999999999999990i",
        Down,
        Up,
        "5.cE+18+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+9999999999999999999990i",
        Up,
        Down,
        "6.0E+18+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.0E+10000000000000000000000+1.0E+9999999999999999999990i",
        Nearest,
        Nearest,
        "5.cE+18+1.0E-10i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18-1.928i",
        Greater,
        Less,
    );
    test(
        "0.8-1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18-1.928i",
        Less,
        Less,
    );
    test(
        "0.8-1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18-1.92i",
        Greater,
        Greater,
    );
    test(
        "0.8-1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18-1.92i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+10000000000000000000000i",
        Floor,
        Ceiling,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+10000000000000000000000i",
        Ceiling,
        Floor,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E+10000000000000000000000i",
        Down,
        Up,
        "5.cE+18+1.928i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+10000000000000000000000i",
        Up,
        Down,
        "6.0E+18+1.92i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E+10000000000000000000000i",
        Nearest,
        Nearest,
        "5.cE+18+1.92i",
        Less,
        Less,
    );
    test(
        "-1.0E+9999999999999999999990+1.0i",
        Floor,
        Ceiling,
        "5.cE+18+3.28i",
        Less,
        Greater,
    );
    test(
        "-1.0E+9999999999999999999990+1.0i",
        Ceiling,
        Floor,
        "6.0E+18+3.27i",
        Greater,
        Less,
    );
    test(
        "-1.0E+9999999999999999999990+1.0i",
        Down,
        Up,
        "5.cE+18+3.28i",
        Less,
        Greater,
    );
    test(
        "-1.0E+9999999999999999999990+1.0i",
        Up,
        Down,
        "6.0E+18+3.27i",
        Greater,
        Less,
    );
    test(
        "-1.0E+9999999999999999999990+1.0i",
        Nearest,
        Nearest,
        "5.cE+18+3.27i",
        Less,
        Less,
    );
    test(
        "-1.0E+100+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.1E+2+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.2E+2+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.1E+2+1.008E+10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.2E+2+1.0E+10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.1E+2+1.0E+10000000000000000000000i",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn digamma_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.digamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).digamma_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = ({z:#x}, \
            {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the argument is close to a pole, and both parts are found without the enclosures
    test(
        "-3.0+0.000001i",
        10,
        10,
        Floor,
        Ceiling,
        "1.418+1.008E+6i",
        Less,
        Greater,
    );
    test(
        "-3.0+0.000001i",
        10,
        10,
        Ceiling,
        Floor,
        "1.42+1.0E+6i",
        Greater,
        Less,
    );
    test(
        "-3.0+0.000001i",
        10,
        10,
        Nearest,
        Nearest,
        "1.418+1.0E+6i",
        Less,
        Less,
    );
    test(
        "0.000001-0.000001i",
        10,
        10,
        Floor,
        Ceiling,
        "-8.04E+5-8.0E+5i",
        Less,
        Greater,
    );
    test(
        "0.000001-0.000001i",
        10,
        10,
        Ceiling,
        Floor,
        "-8.0E+5-8.04E+5i",
        Greater,
        Less,
    );
    test(
        "0.000001-0.000001i",
        10,
        10,
        Nearest,
        Nearest,
        "-8.0E+5-8.0E+5i",
        Greater,
        Greater,
    );
    test(
        "-7.00000100000000000000000001+0.000001i",
        10,
        10,
        Floor,
        Ceiling,
        "8.0E+5+8.04E+5i",
        Less,
        Greater,
    );
    test(
        "-7.00000100000000000000000001+0.000001i",
        10,
        10,
        Ceiling,
        Floor,
        "8.04E+5+8.0E+5i",
        Greater,
        Less,
    );
    test(
        "-7.00000100000000000000000001+0.000001i",
        10,
        10,
        Nearest,
        Nearest,
        "8.0E+5+8.0E+5i",
        Less,
        Less,
    );
    // - the argument is close to a pole, but the precision is high
    test(
        "0.00001+0.00003i",
        100,
        100,
        Floor,
        Ceiling,
        "-1999a.2d5de72b674a3ff65f672+4cccc.cccd1bc1b8bd68aab7108i",
        Less,
        Greater,
    );
    test(
        "0.00001+0.00003i",
        100,
        100,
        Ceiling,
        Floor,
        "-1999a.2d5de72b674a3ff65f67+4cccc.cccd1bc1b8bd68aab71i",
        Greater,
        Less,
    );
    test(
        "0.00001+0.00003i",
        100,
        100,
        Nearest,
        Nearest,
        "-1999a.2d5de72b674a3ff65f672+4cccc.cccd1bc1b8bd68aab71i",
        Less,
        Less,
    );
    test(
        "-2.0+0.00003i",
        200,
        5,
        Floor,
        Ceiling,
        "0.ec3b981c8300c25df544bd72bac9197b429787d20c0c4c598a+5.8E+4i",
        Less,
        Greater,
    );
    test(
        "-2.0+0.00003i",
        200,
        5,
        Ceiling,
        Floor,
        "0.ec3b981c8300c25df544bd72bac9197b429787d20c0c4c598b+5.4E+4i",
        Greater,
        Less,
    );
    test(
        "-2.0+0.00003i",
        200,
        5,
        Nearest,
        Nearest,
        "0.ec3b981c8300c25df544bd72bac9197b429787d20c0c4c598a+5.4E+4i",
        Less,
        Less,
    );
    // - the argument is large, and its imaginary part is much smaller
    test(
        "100000.0+1.0i",
        10,
        10,
        Floor,
        Ceiling,
        "d.dc+0.00001008i",
        Less,
        Greater,
    );
    test(
        "100000.0+1.0i",
        10,
        10,
        Ceiling,
        Floor,
        "d.e+0.00001i",
        Greater,
        Less,
    );
    test(
        "100000.0+1.0i",
        10,
        10,
        Nearest,
        Nearest,
        "d.dc+0.00001i",
        Less,
        Less,
    );
    test(
        "300000.0+3.0i",
        10,
        2,
        Floor,
        Ceiling,
        "e.f4+0.000018i",
        Less,
        Greater,
    );
    test(
        "300000.0+3.0i",
        10,
        2,
        Ceiling,
        Floor,
        "e.f8+0.00001i",
        Greater,
        Less,
    );
    test(
        "300000.0+3.0i",
        10,
        2,
        Nearest,
        Nearest,
        "e.f8+0.00001i",
        Greater,
        Less,
    );
    // - the argument is large, and its imaginary part is much smaller, but larger than the square
    //   root of the real part
    test(
        "1000000000000.0+80000000.0i",
        10,
        10,
        Floor,
        Ceiling,
        "21.4+0.00008i",
        Less,
        Greater,
    );
    test(
        "1000000000000.0+80000000.0i",
        10,
        10,
        Ceiling,
        Floor,
        "21.5+0.00007fei",
        Greater,
        Less,
    );
    test(
        "1000000000000.0+80000000.0i",
        10,
        10,
        Nearest,
        Nearest,
        "21.4+0.00008i",
        Less,
        Greater,
    );
    test(
        "1000000000000.0+80000000.0i",
        10,
        30,
        Floor,
        Ceiling,
        "21.4+0.00008i",
        Less,
        Greater,
    );
    test(
        "1000000000000.0+80000000.0i",
        10,
        30,
        Ceiling,
        Floor,
        "21.5+0.00007ffffffei",
        Greater,
        Less,
    );
    test(
        "1000000000000.0+80000000.0i",
        10,
        30,
        Nearest,
        Nearest,
        "21.4+0.00008i",
        Less,
        Greater,
    );
    // - the quotient of the parts of the argument has many bits
    test(
        "300000.0+1.0i",
        10,
        10,
        Floor,
        Ceiling,
        "e.f4+5.56E-6i",
        Less,
        Greater,
    );
    test(
        "300000.0+1.0i",
        10,
        10,
        Ceiling,
        Floor,
        "e.f8+5.54E-6i",
        Greater,
        Less,
    );
    test(
        "300000.0+1.0i",
        10,
        10,
        Nearest,
        Nearest,
        "e.f8+5.56E-6i",
        Greater,
        Greater,
    );
    test(
        "100001.0-1.0i",
        10,
        10,
        Floor,
        Ceiling,
        "d.dc-f.fcE-6i",
        Less,
        Greater,
    );
    test(
        "100001.0-1.0i",
        10,
        10,
        Ceiling,
        Floor,
        "d.e-0.00001i",
        Greater,
        Less,
    );
    test(
        "100001.0-1.0i",
        10,
        10,
        Nearest,
        Nearest,
        "d.dc-0.00001i",
        Less,
        Less,
    );
    // - the quotient of the parts of the argument has few bits, but the precision is high
    test(
        "100000.0+1.0i",
        10,
        300,
        Floor,
        Ceiling,
        "d.dc+0.00001000007ffffd5554d55552aaab2aaab36db65b6da269a71a69dbb1aef80e14d64241367f3fe8i",
        Less,
        Greater,
    );
    test(
        "100000.0+1.0i",
        10,
        300,
        Ceiling,
        Floor,
        "d.e+0.00001000007ffffd5554d55552aaab2aaab36db65b6da269a71a69dbb1aef80e14d64241367f3fe6i",
        Greater,
        Less,
    );
    test(
        "100000.0+1.0i",
        10,
        300,
        Nearest,
        Nearest,
        "d.dc+0.00001000007ffffd5554d55552aaab2aaab36db65b6da269a71a69dbb1aef80e14d64241367f3fe8i",
        Less,
        Greater,
    );
    // - the argument is on the left side, and its imaginary part is large
    test(
        "-3.8+20.0i",
        10,
        10,
        Floor,
        Ceiling,
        "3.79+1.b2i",
        Less,
        Greater,
    );
    test(
        "-3.8+20.0i",
        10,
        10,
        Ceiling,
        Floor,
        "3.7a+1.b18i",
        Greater,
        Less,
    );
    test(
        "-3.8+20.0i",
        10,
        10,
        Nearest,
        Nearest,
        "3.79+1.b2i",
        Less,
        Greater,
    );
    test(
        "-1.4+300.0i",
        10,
        10,
        Floor,
        Ceiling,
        "6.a4+1.93i",
        Less,
        Greater,
    );
    test(
        "-1.4+300.0i",
        10,
        10,
        Ceiling,
        Floor,
        "6.a6+1.928i",
        Greater,
        Less,
    );
    test(
        "-1.4+300.0i",
        10,
        10,
        Nearest,
        Nearest,
        "6.a4+1.928i",
        Less,
        Less,
    );
    // - the argument is on the left side, and its imaginary part is small
    test(
        "-3.8+0.2i",
        10,
        10,
        Floor,
        Ceiling,
        "1.638+1.25i",
        Less,
        Greater,
    );
    test(
        "-3.8+0.2i",
        10,
        10,
        Ceiling,
        Floor,
        "1.64+1.248i",
        Greater,
        Less,
    );
    test(
        "-3.8+0.2i",
        10,
        10,
        Nearest,
        Nearest,
        "1.638+1.248i",
        Less,
        Less,
    );
    test(
        "-1.4-0.0000000000001i",
        10,
        10,
        Floor,
        Ceiling,
        "3.b6-1.328E-12i",
        Less,
        Greater,
    );
    test(
        "-1.4-0.0000000000001i",
        10,
        10,
        Ceiling,
        Floor,
        "3.b7-1.33E-12i",
        Greater,
        Less,
    );
    test(
        "-1.4-0.0000000000001i",
        10,
        10,
        Nearest,
        Nearest,
        "3.b7-1.33E-12i",
        Greater,
        Less,
    );
    test(
        "-1.8+0.8i",
        10,
        10,
        Floor,
        Ceiling,
        "0.bb4+2.a5i",
        Less,
        Greater,
    );
    test(
        "-1.8+0.8i",
        10,
        10,
        Ceiling,
        Floor,
        "0.bb8+2.a4i",
        Greater,
        Less,
    );
    test(
        "-1.8+0.8i",
        10,
        10,
        Nearest,
        Nearest,
        "0.bb4+2.a4i",
        Less,
        Less,
    );
}

// Checks that the enclosures contain the parts of the value, given those parts with a much higher
// precision, and that they are narrow. The error of the imaginary part is also small relative to
// the imaginary part of the argument.
fn check_bracket(x: &ComplexBigExponentFloat, w: u64) {
    let Some([(re_lo, re_hi), (im_lo, im_hi)]) = complex_digamma_bracket(x, w) else {
        panic!("{x:?} {w}");
    };
    let prec = w + 200;
    let floor = x.digamma_prec_round_ref(prec, prec, Floor, Floor).0;
    let ceiling = x.digamma_prec_round_ref(prec, prec, Ceiling, Ceiling).0;
    assert!(re_lo <= floor.real);
    assert!(ceiling.real <= re_hi);
    assert!(im_lo <= floor.imaginary);
    assert!(ceiling.imaginary <= im_hi);
    let size = floor.real.abs().add_prec(BigExponentFloat::ONE, 64).0;
    assert!(re_hi.sub_prec(re_lo, 64).0 <= size >> (w - 8));
    let size = floor.imaginary.add_prec_val_ref(&x.imaginary, 64).0;
    assert!(im_hi.sub_prec(im_lo, 64).0 <= size >> (w - 8));
}

#[test]
fn test_complex_digamma_bracket() {
    // Many Ziv levels, so that the series ends after an even and an odd number of terms
    for s in [
        "1.0+1.0i",
        "0.5+0.001i",
        "0.5+5.0i",
        "0.75+40.0i",
        "3.0+1.0e-30i",
        "30.0+20.0i",
        "1000.0+0.25i",
        "0.5+1000.0i",
        "-0.75+0.5i",
        "-0.25+1.0e-30i",
        "-2.5+3.0i",
        "-1000.25+0.125i",
        "-3.0+0.25i",
        "-7.5+100.0i",
    ] {
        let x = ComplexBigExponentFloat::from_str(s).unwrap();
        for w in (32..150).chain(600..620) {
            check_bracket(&x, w);
        }
    }
}

#[test]
fn complex_digamma_bracket_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(|(mut x, prec, _)| {
        x.imaginary.abs_assign();
        if x.real.is_finite() && x.imaginary.is_finite() && x.imaginary != 0u32 {
            check_bracket(&x, prec + 32);
        }
    });
}
