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
use malachite_base::num::gamma::traits::{Digamma, DigammaAssign};
use malachite_base::num::logic::traits::SignificantBits;
use malachite_base::oracle_row;
use malachite_base::rounding_modes::RoundingMode::{self, *};
use malachite_float::test_util::generators::{
    complex_float_digamma_part_precs_and_rms_gen, complex_float_digamma_rms_gen, complex_float_gen,
    complex_float_part_precs_gen,
};
use malachite_float::{ComparableComplexFloatRef, ComplexBigExponentFloat, ComplexFloat};
use std::cmp::Ordering::{self, *};
use std::cmp::max;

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
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.digamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().digamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.digamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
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
        "0.50#1-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "1.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "0.50#1-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "1.0#1-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "1.0#1-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "0.50#1-1.6327557024951342255296036948079#100i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "1.0#1-1.6327557024951342255296036948095#100i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "0.50#1-1.6327557024951342255296036948095#100i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "1.0#1-1.6327557024951342255296036948079#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "1.0#1-1.6327557024951342255296036948079#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "0.99616118985551348760723459648390#100-1.0#1i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "0.99616118985551348760723459648469#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "0.99616118985551348760723459648390#100-2.0#1i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "0.99616118985551348760723459648469#100-1.0#1i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "0.99616118985551348760723459648469#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "0.99616051#20-1.6327557024951340#53i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "0.99616146#20-1.6327557024951342#53i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "0.99616051#20-1.6327557024951342#53i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "0.99616146#20-1.6327557024951340#53i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "0.99616146#20-1.6327557024951342#53i",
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
        "Infinity+1.56#5i",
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
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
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
    test("0.0", 10, 5, Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "-0.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("1.0", 10, 5, Nearest, Floor, "-0.57715#10", Greater, Equal);
    test(
        "1.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.57715#10-0.0i",
        Greater,
        Equal,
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
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.094604#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.094604#10-2.12#5i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.59473#10+2.50#5i",
        Greater,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.59473#10-2.62#5i",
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
        "0.99512#10+2.75#5i",
        Greater,
        Less,
    );
    test("2.0", 10, 5, Nearest, Floor, "0.42285#10", Greater, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "-0.86816#10-1.50#5i",
        Less,
        Less,
    );
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        Nearest,
        Floor,
        "-5.0075e29#10-5.15e29#5i",
        Greater,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "0.036499#10", Greater, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.5508#10+1.00#5i",
        Greater,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-0.25928#10+1.38#5i",
        Less,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "0.22314#10+2.38#5i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.91504#10-0.938#5i",
        Greater,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.91797#10-2.62#5i",
        Less,
        Less,
    );
    test(
        "2.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.92969#10+1.75#5i",
        Less,
        Less,
    );
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1074#10-1.75#5i",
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
        "Infinity+1.56#5i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity-1.62#5i",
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
    test(
        "2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.71484#10+1.81#5i",
        Greater,
        Less,
    );
    test(
        "-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.71484#10-1.88#5i",
        Greater,
        Less,
    );
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.0938#10+1.56#5i",
        Less,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.1484#10-1.94#5i",
        Greater,
        Less,
    );
    test(
        "1.0+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.57715#10",
        Greater,
        Equal,
    );
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.023621#10-0.0i",
        Less,
        Equal,
    );
    test(
        "1.46875-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.0068665#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.453125+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.0082703#10",
        Less,
        Equal,
    );
    test(
        "2.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.42285#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.92285#10+3.82e-11#5i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.42285#10+9.66e9#5i",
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
        "0.036499#10",
        Greater,
        Equal,
    );
    test(
        "-0.5-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.036499#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.70312#10",
        Less,
        Equal,
    );
    test(
        "-1.625+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.53906#10",
        Less,
        Equal,
    );
    test(
        "-2.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "4.1562#10-0.0i",
        Less,
        Equal,
    );
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.9590#10",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.4531#10+2.62#5i",
        Less,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.3945#10+0.133#5i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "5.7969#10+2.00#5i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "3.4062#10+1.44#5i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "5.4062#10-0.469#5i",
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
        "Infinity-1.62#5i",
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
        "Infinity-0.0i",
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
        "2.4531#10-2.75#5i",
        Less,
        Less,
    );
    test(
        "4.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "Infinity+1.56#5i",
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
    test(
        "3.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.92285#10-0.0i",
        Greater,
        Equal,
    );
    test(
        "20.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "2.9688#10-0.0i",
        Less,
        Equal,
    );
    test(
        "0.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-4.2266#10-0.0i",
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
            let x = ComplexFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.digamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().digamma_prec(prec_re, prec_im),
                x.digamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "1.0#1-2.0#1i", Greater, Less);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "1.0#1-1.6327557024951342255296036948079#100i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "0.99616118985551348760723459648469#100-2.0#1i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "0.99616146#20-1.6327557024951342#53i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "Infinity+1.56#5i", Equal, Less);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 5, "-Infinity", Equal, Equal);
    test("-0.0", 10, 5, "Infinity", Equal, Equal);
    test("-0.0i", 10, 5, "-Infinity-0.0i", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("1.0", 10, 5, "-0.57715#10", Greater, Equal);
    test("1.0-0.0i", 10, 5, "-0.57715#10-0.0i", Greater, Equal);
    test("-1.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0i", 10, 5, "0.094604#10+2.12#5i", Less, Greater);
    test("-1.0i", 10, 5, "0.094604#10-2.12#5i", Less, Less);
    test("-1.0+1.0i", 10, 5, "0.59473#10+2.62#5i", Greater, Greater);
    test("-1.0-1.0i", 10, 5, "0.59473#10-2.62#5i", Greater, Less);
    test("-2.0", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "0.99512#10+2.75#5i", Greater, Less);
    test("2.0", 10, 5, "0.42285#10", Greater, Equal);
    test("0.5-0.5i", 10, 5, "-0.86816#10-1.44#5i", Less, Greater);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "-5.0075e29#10-4.95e29#5i",
        Greater,
        Greater,
    );
    test("-0.5", 10, 5, "0.036499#10", Greater, Equal);
    test("3.0+4.0i", 10, 5, "1.5508#10+1.00#5i", Greater, Less);
    test("0.6+0.8i", 10, 5, "-0.25928#10+1.38#5i", Less, Less);
    test("-0.4+0.8i", 10, 5, "0.22314#10+2.38#5i", Greater, Less);
    test("2.0-2.0i", 10, 5, "0.91504#10-0.906#5i", Greater, Greater);
    test("-1.5-1.5i", 10, 5, "0.91797#10-2.50#5i", Less, Greater);
    test("2.5i", 10, 5, "0.92969#10+1.75#5i", Less, Less);
    test("-0.0-3.0i", 10, 5, "1.1074#10-1.75#5i", Less, Less);
    test("Infinity+1.0i", 10, 5, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "Infinity+1.56#5i", Equal, Less);
    test("-2.0-Infinity*i", 10, 5, "Infinity-1.56#5i", Equal, Greater);
    test("-Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 5, "0.71484#10+1.81#5i", Greater, Less);
    test("-2.0i", 10, 5, "0.71484#10-1.81#5i", Greater, Greater);
    test("0.5+3.0i", 10, 5, "1.0938#10+1.56#5i", Less, Less);
    test("-0.5-3.0i", 10, 5, "1.1484#10-1.88#5i", Greater, Greater);
    test("1.0+0.0i", 10, 5, "-0.57715#10", Greater, Equal);
    test("1.4375-0.0i", 10, 5, "-0.023621#10-0.0i", Less, Equal);
    test("1.46875-0.0i", 10, 5, "0.0068665#10-0.0i", Greater, Equal);
    test("1.453125+0.0i", 10, 5, "-0.0082703#10", Less, Equal);
    test("2.0-0.0i", 10, 5, "0.42285#10-0.0i", Greater, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        "0.92285#10+4.00e-11#5i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        "0.42285#10+1.02e10#5i",
        Greater,
        Greater,
    );
    test("-7.0-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "0.036499#10", Greater, Equal);
    test("-0.5-0.0i", 10, 5, "0.036499#10-0.0i", Greater, Equal);
    test("-1.5+0.0i", 10, 5, "0.70312#10", Less, Equal);
    test("-1.625+0.0i", 10, 5, "-0.53906#10", Less, Equal);
    test("-2.25-0.0i", 10, 5, "4.1562#10-0.0i", Less, Equal);
    test("-2.75+0.0i", 10, 5, "-1.9590#10", Greater, Equal);
    test("-10.0+5.0i", 10, 5, "2.4531#10+2.75#5i", Less, Greater);
    test("30.0+4.0i", 10, 5, "3.3945#10+0.133#5i", Greater, Less);
    test("-30.25+0.125i", 10, 5, "5.7969#10+2.00#5i", Less, Less);
    test("4.0+30.0i", 10, 5, "3.4062#10+1.44#5i", Less, Less);
    test("200.0-100.0i", 10, 5, "5.4062#10-0.469#5i", Less, Less);
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "Infinity-1.56#5i", Equal, Greater);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", 10, 5, "Infinity", Equal, Equal);
    test("Infinity-4.0i", 10, 5, "Infinity-0.0i", Equal, Equal);
    test("-2.0+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-7.0+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-10.0-5.0i", 10, 5, "2.4531#10-2.75#5i", Less, Less);
    test("4.0+Infinity*i", 10, 5, "Infinity+1.56#5i", Equal, Less);
    test("-Infinity-4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", 10, 5, "0.92285#10-0.0i", Greater, Equal);
    test("20.0-0.0i", 10, 5, "2.9688#10-0.0i", Less, Equal);
    test("0.25-0.0i", 10, 5, "-4.2266#10-0.0i", Greater, Equal);
}

#[test]
fn test_digamma_round() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        let (o_re_1, o_im_1) = z_1.digamma_round_assign(rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone().digamma_round(rm_re, rm_im),
            x.digamma_round_ref(rm_re, rm_im),
            (z_1, o_re_1, o_im_1),
        ] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
            assert_eq!(o_re, o_re_out);
            assert_eq!(o_im, o_im_out);
        }
    };
    test(
        "0.33333333-2.7182818i",
        Floor,
        Ceiling,
        "0.9961611852#27-1.632755697#27i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Ceiling,
        Floor,
        "0.9961611927#27-1.632755712#27i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Down,
        Up,
        "0.9961611852#27-1.632755712#27i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        Up,
        Down,
        "0.9961611927#27-1.632755697#27i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        Nearest,
        Nearest,
        "0.9961611927#27-1.632755697#27i",
        Greater,
        Greater,
    );
    test("NaN", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "1.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test("NaN-Infinity*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-0.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity-2.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test(
        "Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("Infinity+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "-Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("0.0", Nearest, Floor, "-Infinity", Equal, Equal);
    test("-0.0", Nearest, Floor, "Infinity", Equal, Equal);
    test("-0.0i", Nearest, Floor, "-Infinity-0.0i", Equal, Equal);
    test("-0.0-0.0i", Nearest, Floor, "Infinity-0.0i", Equal, Equal);
    test("1.0", Nearest, Floor, "-0.50#1", Greater, Equal);
    test("1.0-0.0i", Nearest, Floor, "-0.50#1-0.0i", Greater, Equal);
    test("-1.0", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-1.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("1.0i", Nearest, Floor, "0.12#1+2.0#1i", Greater, Less);
    test("-1.0i", Nearest, Floor, "0.12#1-4.0#1i", Greater, Less);
    test("-1.0+1.0i", Nearest, Floor, "0.50#1+2.0#1i", Less, Less);
    test("-1.0-1.0i", Nearest, Floor, "0.50#1-4.0#1i", Less, Less);
    test("-2.0", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-3.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-2.0+1.0i", Nearest, Floor, "1.0#1+2.0#1i", Greater, Less);
    test("2.0", Nearest, Floor, "0.50#1", Greater, Equal);
    test("0.5-0.5i", Nearest, Floor, "-1.0#1-2.0#1i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        Nearest,
        Floor,
        "-5.001e29#7-5.051e29#7i",
        Greater,
        Less,
    );
    test("-0.5", Nearest, Floor, "0.031#1", Less, Equal);
    test("3.0+4.0i", Nearest, Floor, "1.5#2+1.0#2i", Less, Less);
    test(
        "0.6+0.8i",
        Nearest,
        Floor,
        "-0.250#4+1.38#4i",
        Greater,
        Less,
    );
    test("-0.4+0.8i", Nearest, Floor, "0.219#4+2.25#4i", Less, Less);
    test("2.0-2.0i", Nearest, Floor, "1.0#1-1.0#1i", Greater, Less);
    test("-1.5-1.5i", Nearest, Floor, "1.0#2-3.0#2i", Greater, Less);
    test("2.5i", Nearest, Floor, "0.88#3+1.8#3i", Less, Less);
    test("-0.0-3.0i", Nearest, Floor, "1.0#2-2.0#2i", Less, Less);
    test("Infinity+1.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test("-Infinity-1.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "2.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test(
        "-2.0-Infinity*i",
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test(
        "-Infinity+Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0i", Nearest, Floor, "0.50#1+1.0#1i", Less, Less);
    test("-2.0i", Nearest, Floor, "0.50#1-2.0#1i", Less, Less);
    test("0.5+3.0i", Nearest, Floor, "1.0#2+1.5#2i", Less, Less);
    test("-0.5-3.0i", Nearest, Floor, "1.0#2-2.0#2i", Less, Less);
    test("1.0+0.0i", Nearest, Floor, "-0.50#1", Greater, Equal);
    test(
        "1.4375-0.0i",
        Nearest,
        Floor,
        "-0.0234#5-0.0i",
        Greater,
        Equal,
    );
    test(
        "1.46875-0.0i",
        Nearest,
        Floor,
        "0.00684#6-0.0i",
        Less,
        Equal,
    );
    test("1.453125+0.0i", Nearest, Floor, "-0.008301#7", Less, Equal);
    test("2.0-0.0i", Nearest, Floor, "0.50#1-0.0i", Greater, Equal);
    test(
        "3.0+1.0e-10i",
        Nearest,
        Floor,
        "0.9219#7+3.911e-11#7i",
        Less,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        Nearest,
        Floor,
        "0.4219#7+9.932e9#7i",
        Less,
        Less,
    );
    test("-7.0-0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-0.5+0.0i", Nearest, Floor, "0.031#1", Less, Equal);
    test("-0.5-0.0i", Nearest, Floor, "0.031#1-0.0i", Less, Equal);
    test("-1.5+0.0i", Nearest, Floor, "0.75#2", Greater, Equal);
    test("-1.625+0.0i", Nearest, Floor, "-0.562#4", Less, Equal);
    test("-2.25-0.0i", Nearest, Floor, "4.00#4-0.0i", Less, Equal);
    test("-2.75+0.0i", Nearest, Floor, "-2.00#4", Less, Equal);
    test("-10.0+5.0i", Nearest, Floor, "2.5#3+2.5#3i", Greater, Less);
    test(
        "30.0+4.0i",
        Nearest,
        Floor,
        "3.50#4+0.125#4i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        Nearest,
        Floor,
        "5.812#7+2.031#7i",
        Greater,
        Less,
    );
    test("4.0+30.0i", Nearest, Floor, "3.50#4+1.38#4i", Greater, Less);
    test(
        "200.0-100.0i",
        Nearest,
        Floor,
        "5.50#5-0.469#5i",
        Greater,
        Less,
    );
    test("-Infinity+4.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test(
        "4.0-Infinity*i",
        Nearest,
        Floor,
        "Infinity-2.0#1i",
        Equal,
        Less,
    );
    test(
        "Infinity-Infinity*i",
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test("2.0+NaN*i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", Nearest, Floor, "Infinity", Equal, Equal);
    test(
        "Infinity-4.0i",
        Nearest,
        Floor,
        "Infinity-0.0i",
        Equal,
        Equal,
    );
    test("-2.0+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-7.0+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-10.0-5.0i", Nearest, Floor, "2.5#3-3.0#3i", Greater, Less);
    test(
        "4.0+Infinity*i",
        Nearest,
        Floor,
        "Infinity+1.0#1i",
        Equal,
        Less,
    );
    test("-Infinity-4.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", Nearest, Floor, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", Nearest, Floor, "1.0#2-0.0i", Greater, Equal);
    test("20.0-0.0i", Nearest, Floor, "3.0#3-0.0i", Greater, Equal);
    test("0.25-0.0i", Nearest, Floor, "-4.0#1-0.0i", Greater, Equal);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_3() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_3() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_prec_round_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_round_ref_fail_4() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_round_assign_fail_4() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_prec_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn digamma_prec_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec(10, 0);
}

#[test]
#[should_panic]
fn digamma_prec_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn digamma_prec_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_prec_assign(10, 0);
}

#[test]
#[should_panic]
fn digamma_round_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round(Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_round_ref_fail_1() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round_ref(Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_round_assign_fail_1() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round_assign(Exact, Floor);
}

#[test]
#[should_panic]
fn digamma_round_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round(Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_round_ref_fail_2() {
    let x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round_ref(Floor, Exact);
}

#[test]
#[should_panic]
fn digamma_round_assign_fail_2() {
    let mut x = ComplexFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.digamma_round_assign(Floor, Exact);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (ComplexFloat, u64, u64, RoundingMode, RoundingMode),
) {
    let (z, o_re, o_im) = x.digamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.digamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().digamma_prec_round(prec_re, prec_im, rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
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
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&(&z).conjugate())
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
    if x.real.lt_abs(&1000000u32) && x.imaginary.lt_abs(&1000000u32) && x != 0u32 {
        // - agrees with `ComplexBigExponentFloat`, if there is no overflow or underflow
        let (z_alt, o_re_alt, o_im_alt) =
            ComplexBigExponentFloat::from(&x).digamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        if !z.real.is_nan() && !z.imaginary.is_nan() {
            assert_eq!(z_alt, ComplexBigExponentFloat::from(&z));
        }
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
}

#[test]
fn digamma_prec_round_properties() {
    complex_float_digamma_part_precs_and_rms_gen().test_properties(digamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_prec_helper((x, prec_re, prec_im): (ComplexFloat, u64, u64)) {
    let (z, o_re, o_im) = x.digamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.digamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().digamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) = x.digamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn digamma_prec_properties() {
    complex_float_part_precs_gen().test_properties(digamma_prec_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_round_helper((x, rm_re, rm_im): (ComplexFloat, RoundingMode, RoundingMode)) {
    let (z, o_re, o_im) = x.digamma_round_ref(rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.digamma_round_assign(rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().digamma_round(rm_re, rm_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let prec = max(x.real.significant_bits(), x.imaginary.significant_bits());
    let (z_alt, o_re_alt, o_im_alt) = x.digamma_prec_round_ref(prec, prec, rm_re, rm_im);
    assert_eq!(
        ComparableComplexFloatRef(&z_alt),
        ComparableComplexFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn digamma_round_properties() {
    complex_float_digamma_rms_gen().test_properties(digamma_round_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn digamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexFloat::from_string_base(16, s).unwrap();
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
                "az_complex_float",
                "({:#x}).digamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({:#x}, {o_re:?}, \
                {o_im:?})",
                ComparableComplexFloatRef(&ComplexFloat::from_string_base(16, s).unwrap()),
                ComparableComplexFloatRef(&z)
            );
        }
        assert!(z.is_valid());
        assert_eq!(ComparableComplexFloatRef(&z).to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    test("1.0E-8000000", Floor, Ceiling, "-1.1E+8000000", Less, Equal);
    test(
        "1.0E-8000000",
        Ceiling,
        Floor,
        "-1.0E+8000000",
        Greater,
        Equal,
    );
    test("1.0E-8000000", Down, Up, "-1.0E+8000000", Greater, Equal);
    test("1.0E-8000000", Up, Down, "-1.1E+8000000", Less, Equal);
    test(
        "1.0E-8000000",
        Nearest,
        Nearest,
        "-1.0E+8000000",
        Greater,
        Equal,
    );
    test("-1.0E-8000000", Floor, Ceiling, "f.8E+7999999", Less, Equal);
    test(
        "-1.0E-8000000",
        Ceiling,
        Floor,
        "1.0E+8000000",
        Greater,
        Equal,
    );
    test("-1.0E-8000000", Down, Up, "f.8E+7999999", Less, Equal);
    test("-1.0E-8000000", Up, Down, "1.0E+8000000", Greater, Equal);
    test(
        "-1.0E-8000000",
        Nearest,
        Nearest,
        "1.0E+8000000",
        Greater,
        Equal,
    );
    test(
        "1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.98+1.008E+8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.90+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000i",
        Down,
        Up,
        "-0.90+1.008E+8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000i",
        Up,
        Down,
        "-0.98+1.000E+8000000i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.90+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.98-1.000E+8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.90-1.008E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-8000000i",
        Down,
        Up,
        "-0.90-1.008E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E-8000000i",
        Up,
        Down,
        "-0.98-1.000E+8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.90-1.000E+8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Floor,
        Ceiling,
        "-8.8E+7999999+8.04E+7999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Ceiling,
        Floor,
        "-8.0E+7999999+8.00E+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Down,
        Up,
        "-8.0E+7999999+8.04E+7999999i",
        Greater,
        Greater,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Up,
        Down,
        "-8.8E+7999999+8.00E+7999999i",
        Less,
        Less,
    );
    test(
        "1.0E-8000000+1.0E-8000000i",
        Nearest,
        Nearest,
        "-8.0E+7999999+8.00E+7999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+5.0E-8000000i",
        Floor,
        Ceiling,
        "1.6E+7999999+2.5bE+7999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+5.0E-8000000i",
        Ceiling,
        Floor,
        "1.7E+7999999+2.5aE+7999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+5.0E-8000000i",
        Down,
        Up,
        "1.6E+7999999+2.5bE+7999999i",
        Less,
        Greater,
    );
    test(
        "-3.0E-8000000+5.0E-8000000i",
        Up,
        Down,
        "1.7E+7999999+2.5aE+7999999i",
        Greater,
        Less,
    );
    test(
        "-3.0E-8000000+5.0E-8000000i",
        Nearest,
        Nearest,
        "1.7E+7999999+2.5aE+7999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Floor,
        Ceiling,
        "-1.0E+4000000+1.000E+3000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Ceiling,
        Floor,
        "-f.8E+3999999+f.fcE+2999999i",
        Greater,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Down,
        Up,
        "-f.8E+3999999+1.000E+3000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Up,
        Down,
        "-1.0E+4000000+f.fcE+2999999i",
        Less,
        Less,
    );
    test(
        "1.0E-4000000+1.0E-5000000i",
        Nearest,
        Nearest,
        "-1.0E+4000000+1.000E+3000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000-1.0E-4000000i",
        Floor,
        Ceiling,
        "-1.0E+3000000-f.fcE+3999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000-1.0E-4000000i",
        Ceiling,
        Floor,
        "-f.8E+2999999-1.000E+4000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000-1.0E-4000000i",
        Down,
        Up,
        "-f.8E+2999999-1.000E+4000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000-1.0E-4000000i",
        Up,
        Down,
        "-1.0E+3000000-f.fcE+3999999i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000-1.0E-4000000i",
        Nearest,
        Nearest,
        "-1.0E+3000000-1.000E+4000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "-0.98+1.a58E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "-0.90+1.a50E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Down,
        Up,
        "-0.90+1.a58E-8000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-8000000i",
        Up,
        Down,
        "-0.98+1.a50E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "-0.90+1.a50E-8000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.090+8.f0E-8000000i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.098+8.ecE-8000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Down,
        Up,
        "0.090+8.f0E-8000000i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-8000000i",
        Up,
        Down,
        "0.098+8.ecE-8000000i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.098+8.f0E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-2.8-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.1-9.88E-8000000i",
        Less,
        Greater,
    );
    test(
        "-2.8-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.2-9.8cE-8000000i",
        Greater,
        Less,
    );
    test(
        "-2.8-1.0E-8000000i",
        Down,
        Up,
        "1.1-9.8cE-8000000i",
        Less,
        Less,
    );
    test(
        "-2.8-1.0E-8000000i",
        Up,
        Down,
        "1.2-9.88E-8000000i",
        Greater,
        Greater,
    );
    test(
        "-2.8-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.2-9.8cE-8000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-8000000i",
        Floor,
        Ceiling,
        "0.e8+1.008E+8000000i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-8000000i",
        Ceiling,
        Floor,
        "0.f0+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-8000000i",
        Down,
        Up,
        "0.e8+1.008E+8000000i",
        Less,
        Greater,
    );
    test(
        "-2.0+1.0E-8000000i",
        Up,
        Down,
        "0.f0+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-2.0+1.0E-8000000i",
        Nearest,
        Nearest,
        "0.f0+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0-1.0E-8000000i",
        Floor,
        Ceiling,
        "1.4-1.000E+8000000i",
        Less,
        Greater,
    );
    test(
        "-3.0-1.0E-8000000i",
        Ceiling,
        Floor,
        "1.5-1.008E+8000000i",
        Greater,
        Less,
    );
    test(
        "-3.0-1.0E-8000000i",
        Down,
        Up,
        "1.4-1.008E+8000000i",
        Less,
        Less,
    );
    test(
        "-3.0-1.0E-8000000i",
        Up,
        Down,
        "1.5-1.000E+8000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0-1.0E-8000000i",
        Nearest,
        Nearest,
        "1.4-1.000E+8000000i",
        Less,
        Greater,
    );
    test("1.0E+8000000", Floor, Ceiling, "1.5E+6", Less, Equal);
    test("1.0E+8000000", Ceiling, Floor, "1.6E+6", Greater, Equal);
    test("1.0E+8000000", Down, Up, "1.5E+6", Less, Equal);
    test("1.0E+8000000", Up, Down, "1.6E+6", Greater, Equal);
    test("1.0E+8000000", Nearest, Nearest, "1.5E+6", Less, Equal);
    test(
        "1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6+1.928i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6+1.920i",
        Greater,
        Less,
    );
    test("1.0E+8000000i", Down, Up, "1.5E+6+1.928i", Less, Greater);
    test("1.0E+8000000i", Up, Down, "1.6E+6+1.920i", Greater, Less);
    test(
        "1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6+1.920i",
        Less,
        Less,
    );
    test(
        "-1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6-1.928i",
        Greater,
        Less,
    );
    test("-1.0E+8000000i", Down, Up, "1.5E+6-1.928i", Less, Less);
    test(
        "-1.0E+8000000i",
        Up,
        Down,
        "1.6E+6-1.920i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6+0.c90i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0E+8000000i",
        Down,
        Up,
        "1.5E+6+0.c94i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+8000000i",
        Up,
        Down,
        "1.6E+6+0.c90i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6+0.c90i",
        Less,
        Less,
    );
    test(
        "-1.0E+8000000+1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6+2.5ci",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6+2.5bi",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+1.0E+8000000i",
        Down,
        Up,
        "1.5E+6+2.5ci",
        Less,
        Greater,
    );
    test(
        "-1.0E+8000000+1.0E+8000000i",
        Up,
        Down,
        "1.6E+6+2.5bi",
        Greater,
        Less,
    );
    test(
        "-1.0E+8000000+1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6+2.5bi",
        Less,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Floor,
        Ceiling,
        "1.5E+6+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0i",
        Ceiling,
        Floor,
        "1.6E+6+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Down,
        Up,
        "1.5E+6+1.008E-8000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0i",
        Up,
        Down,
        "1.6E+6+1.000E-8000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0i",
        Nearest,
        Nearest,
        "1.5E+6+1.000E-8000000i",
        Less,
        Less,
    );
    test(
        "1.0E+8000000-3.0E-8000000i",
        Floor,
        Ceiling,
        "1.5E+6-3.00E-16000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000-3.0E-8000000i",
        Ceiling,
        Floor,
        "1.6E+6-3.01E-16000000i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000-3.0E-8000000i",
        Down,
        Up,
        "1.5E+6-3.01E-16000000i",
        Less,
        Less,
    );
    test(
        "1.0E+8000000-3.0E-8000000i",
        Up,
        Down,
        "1.6E+6-3.00E-16000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E+8000000-3.0E-8000000i",
        Nearest,
        Nearest,
        "1.5E+6-3.00E-16000000i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+7999990i",
        Floor,
        Ceiling,
        "1.5E+6+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+7999990i",
        Ceiling,
        Floor,
        "1.6E+6+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0E+7999990i",
        Down,
        Up,
        "1.5E+6+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "1.0E+8000000+1.0E+7999990i",
        Up,
        Down,
        "1.6E+6+f.fcE-11i",
        Greater,
        Less,
    );
    test(
        "1.0E+8000000+1.0E+7999990i",
        Nearest,
        Nearest,
        "1.5E+6+1.000E-10i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "0.8-1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6-1.928i",
        Greater,
        Less,
    );
    test("0.8-1.0E+8000000i", Down, Up, "1.5E+6-1.928i", Less, Less);
    test(
        "0.8-1.0E+8000000i",
        Up,
        Down,
        "1.6E+6-1.920i",
        Greater,
        Greater,
    );
    test(
        "0.8-1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6-1.920i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+8000000i",
        Floor,
        Ceiling,
        "1.5E+6+1.928i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+8000000i",
        Ceiling,
        Floor,
        "1.6E+6+1.920i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E+8000000i",
        Down,
        Up,
        "1.5E+6+1.928i",
        Less,
        Greater,
    );
    test(
        "-0.4+1.0E+8000000i",
        Up,
        Down,
        "1.6E+6+1.920i",
        Greater,
        Less,
    );
    test(
        "-0.4+1.0E+8000000i",
        Nearest,
        Nearest,
        "1.5E+6+1.920i",
        Less,
        Less,
    );
    test(
        "-1.0E+7999990+1.0i",
        Floor,
        Ceiling,
        "1.5E+6+3.28i",
        Less,
        Greater,
    );
    test(
        "-1.0E+7999990+1.0i",
        Ceiling,
        Floor,
        "1.6E+6+3.27i",
        Greater,
        Less,
    );
    test(
        "-1.0E+7999990+1.0i",
        Down,
        Up,
        "1.5E+6+3.28i",
        Less,
        Greater,
    );
    test(
        "-1.0E+7999990+1.0i",
        Up,
        Down,
        "1.6E+6+3.27i",
        Greater,
        Less,
    );
    test(
        "-1.0E+7999990+1.0i",
        Nearest,
        Nearest,
        "1.5E+6+3.27i",
        Less,
        Less,
    );
    test(
        "-1.0E+100+1.0E-8000000i",
        Floor,
        Ceiling,
        "1.1E+2+1.008E+8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+1.0E-8000000i",
        Ceiling,
        Floor,
        "1.2E+2+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+1.0E-8000000i",
        Down,
        Up,
        "1.1E+2+1.008E+8000000i",
        Less,
        Greater,
    );
    test(
        "-1.0E+100+1.0E-8000000i",
        Up,
        Down,
        "1.2E+2+1.000E+8000000i",
        Greater,
        Less,
    );
    test(
        "-1.0E+100+1.0E-8000000i",
        Nearest,
        Nearest,
        "1.1E+2+1.000E+8000000i",
        Less,
        Less,
    );
    test("1.0E-268435456", Floor, Ceiling, "-Infinity", Less, Equal);
    test(
        "1.0E-268435456",
        Ceiling,
        Floor,
        "-7.cE+268435455",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456",
        Down,
        Up,
        "-7.cE+268435455",
        Greater,
        Equal,
    );
    test("1.0E-268435456", Up, Down, "-Infinity", Less, Equal);
    test("1.0E-268435456", Nearest, Nearest, "-Infinity", Less, Equal);
    test(
        "-1.0E-268435456",
        Floor,
        Ceiling,
        "7.cE+268435455",
        Less,
        Equal,
    );
    test(
        "-1.0E-268435456",
        Ceiling,
        Floor,
        "Infinity",
        Greater,
        Equal,
    );
    test("-1.0E-268435456", Down, Up, "7.cE+268435455", Less, Equal);
    test("-1.0E-268435456", Up, Down, "Infinity", Greater, Equal);
    test(
        "-1.0E-268435456",
        Nearest,
        Nearest,
        "Infinity",
        Greater,
        Equal,
    );
    test(
        "1.0E-268435456i",
        Floor,
        Ceiling,
        "-0.98+Infinity*i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Ceiling,
        Floor,
        "-0.90+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435456i",
        Down,
        Up,
        "-0.90+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435456i",
        Up,
        Down,
        "-0.98+7.feE+268435455i",
        Less,
        Less,
    );
    test(
        "1.0E-268435456i",
        Nearest,
        Nearest,
        "-0.90+Infinity*i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435455+1.0E-268435455i",
        Floor,
        Ceiling,
        "-8.8E+268435454+8.04E+268435454i",
        Less,
        Greater,
    );
    test(
        "1.0E-268435455+1.0E-268435455i",
        Ceiling,
        Floor,
        "-8.0E+268435454+8.00E+268435454i",
        Greater,
        Less,
    );
    test(
        "1.0E-268435455+1.0E-268435455i",
        Down,
        Up,
        "-8.0E+268435454+8.04E+268435454i",
        Greater,
        Greater,
    );
    test(
        "1.0E-268435455+1.0E-268435455i",
        Up,
        Down,
        "-8.8E+268435454+8.00E+268435454i",
        Less,
        Less,
    );
    test(
        "1.0E-268435455+1.0E-268435455i",
        Nearest,
        Nearest,
        "-8.0E+268435454+8.00E+268435454i",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E-100000000i",
        Floor,
        Ceiling,
        "2.0E+7+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E-100000000i",
        Ceiling,
        Floor,
        "2.2E+7",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E-100000000i",
        Down,
        Up,
        "2.0E+7+1.000E-268435456i",
        Less,
        Greater,
    );
    test(
        "1.0E+200000000+1.0E-100000000i",
        Up,
        Down,
        "2.2E+7",
        Greater,
        Less,
    );
    test(
        "1.0E+200000000+1.0E-100000000i",
        Nearest,
        Nearest,
        "2.2E+7",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-268435456i",
        Floor,
        Ceiling,
        "0.6c+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-268435456i",
        Ceiling,
        Floor,
        "0.70+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-268435456i",
        Down,
        Up,
        "0.6c+Infinity*i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-268435456i",
        Up,
        Down,
        "0.70+7.feE+268435455i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-268435456i",
        Nearest,
        Nearest,
        "0.6c+Infinity*i",
        Less,
        Greater,
    );
}

#[test]
fn test_digamma() {
    let test = |s, out: &str| {
        let x = ComplexFloat::from_str(s).unwrap();
        let mut z_1 = x.clone();
        z_1.digamma_assign();
        for z in [x.clone().digamma(), (&x).digamma(), z_1] {
            assert!(z.is_valid());
            assert_eq!(ComparableComplexFloatRef(&z).to_string(), out);
        }
    };
    test("0.33333333-2.7182818i", "0.9961611927#27-1.632755697#27i");
    test("NaN", "NaN+NaN*i");
    test("NaN-0.0i", "NaN+NaN*i");
    test("NaN+NaN*i", "NaN+NaN*i");
    test("1.0+NaN*i", "NaN+NaN*i");
    test("NaN+1.0i", "NaN+NaN*i");
    test("1.0+Infinity*i", "Infinity+2.0#1i");
    test("NaN-Infinity*i", "NaN+NaN*i");
    test("Infinity", "Infinity");
    test("Infinity-0.0i", "Infinity-0.0i");
    test("Infinity-2.0i", "Infinity-0.0i");
    test("Infinity+Infinity*i", "NaN+NaN*i");
    test("Infinity+NaN*i", "NaN+NaN*i");
    test("-Infinity", "NaN+NaN*i");
    test("-Infinity-0.0i", "NaN+NaN*i");
    test("-Infinity+1.0i", "NaN+NaN*i");
    test("-Infinity-Infinity*i", "NaN+NaN*i");
    test("0.0", "-Infinity");
    test("-0.0", "Infinity");
    test("-0.0i", "-Infinity-0.0i");
    test("-0.0-0.0i", "Infinity-0.0i");
    test("1.0", "-0.50#1");
    test("1.0-0.0i", "-0.50#1-0.0i");
    test("-1.0", "NaN+NaN*i");
    test("-1.0-0.0i", "NaN+NaN*i");
    test("1.0i", "0.12#1+2.0#1i");
    test("-1.0i", "0.12#1-2.0#1i");
    test("-1.0+1.0i", "0.50#1+2.0#1i");
    test("-1.0-1.0i", "0.50#1-2.0#1i");
    test("-2.0", "NaN+NaN*i");
    test("-2.0-0.0i", "NaN+NaN*i");
    test("-3.0-0.0i", "NaN+NaN*i");
    test("-2.0+1.0i", "1.0#1+2.0#1i");
    test("2.0", "0.50#1");
    test("0.5-0.5i", "-1.0#1-1.0#1i");
    test("-0.5", "0.031#1");
    test("3.0+4.0i", "1.5#2+1.0#2i");
    test("0.6+0.8i", "-0.250#4+1.38#4i");
    test("-0.4+0.8i", "0.219#4+2.50#4i");
    test("2.0-2.0i", "1.0#1-1.0#1i");
    test("-1.5-1.5i", "1.0#2-3.0#2i");
    test("2.5i", "0.88#3+1.8#3i");
    test("-0.0-3.0i", "1.0#2-1.5#2i");
    test("Infinity+1.0i", "Infinity");
    test("-Infinity-1.0i", "NaN+NaN*i");
    test("2.0+Infinity*i", "Infinity+2.0#1i");
    test("-2.0-Infinity*i", "Infinity-2.0#1i");
    test("-Infinity+Infinity*i", "NaN+NaN*i");
    test("2.0i", "0.50#1+2.0#1i");
    test("-2.0i", "0.50#1-2.0#1i");
    test("0.5+3.0i", "1.0#2+1.5#2i");
    test("-0.5-3.0i", "1.0#2-2.0#2i");
    test("1.0+0.0i", "-0.50#1");
    test("1.4375-0.0i", "-0.0234#5-0.0i");
    test("1.46875-0.0i", "0.00684#6-0.0i");
    test("1.453125+0.0i", "-0.008301#7");
    test("2.0-0.0i", "0.50#1-0.0i");
    test("-7.0-0.0i", "NaN+NaN*i");
    test("-0.5+0.0i", "0.031#1");
    test("-0.5-0.0i", "0.031#1-0.0i");
    test("-1.5+0.0i", "0.75#2");
    test("-1.625+0.0i", "-0.562#4");
    test("-2.25-0.0i", "4.00#4-0.0i");
    test("-2.75+0.0i", "-2.00#4");
    test("-10.0+5.0i", "2.5#3+2.5#3i");
    test("30.0+4.0i", "3.50#4+0.141#4i");
    test("-30.25+0.125i", "5.812#7+2.062#7i");
    test("4.0+30.0i", "3.50#4+1.50#4i");
    test("200.0-100.0i", "5.50#5-0.469#5i");
    test("-Infinity+4.0i", "NaN+NaN*i");
    test("4.0-Infinity*i", "Infinity-2.0#1i");
    test("Infinity-Infinity*i", "NaN+NaN*i");
    test("2.0+NaN*i", "NaN+NaN*i");
    test("NaN+0.0i", "NaN+NaN*i");
    test("Infinity+4.0i", "Infinity");
    test("Infinity-4.0i", "Infinity-0.0i");
    test("-2.0+0.0i", "NaN+NaN*i");
    test("-7.0+0.0i", "NaN+NaN*i");
    test("-10.0-5.0i", "2.5#3-2.5#3i");
    test("4.0+Infinity*i", "Infinity+2.0#1i");
    test("-Infinity-4.0i", "NaN+NaN*i");
    test("-Infinity+0.0i", "NaN+NaN*i");
    test("3.0-0.0i", "1.0#2-0.0i");
    test("20.0-0.0i", "3.0#3-0.0i");
    test("0.25-0.0i", "-4.0#1-0.0i");
}

#[allow(clippy::needless_pass_by_value)]
fn digamma_helper(x: ComplexFloat) {
    let z = (&x).digamma();
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    z_1.digamma_assign();
    for z_alt in [x.clone().digamma(), z_1] {
        assert_eq!(
            ComparableComplexFloatRef(&z_alt),
            ComparableComplexFloatRef(&z)
        );
    }
    assert_eq!(
        ComparableComplexFloatRef(&x.digamma_round_ref(Nearest, Nearest).0),
        ComparableComplexFloatRef(&z)
    );
}

#[test]
fn digamma_properties() {
    complex_float_gen().test_properties(digamma_helper);
}
