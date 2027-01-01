// Copyright © 2027 Mikhail Hogrefe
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
    complex_big_exponent_float_part_precs_gen_var_2,
    complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen,
};
use std::cmp::Ordering::{self, *};

#[test]
fn test_reciprocal_gamma_prec_round() {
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
            z_1.reciprocal_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
        for (z, o_re, o_im) in [
            x.clone()
                .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
            x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im),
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
        "32.0-8.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Ceiling,
        Floor,
        "64.0-16.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Down,
        Up,
        "32.0-16.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Up,
        Down,
        "64.0-8.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        1,
        Nearest,
        Nearest,
        "32.0-8.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Floor,
        Ceiling,
        "32.0-8.380480491137582289934898614083i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Ceiling,
        Floor,
        "64.0-8.3804804911375822899348986140951i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Down,
        Up,
        "32.0-8.3804804911375822899348986140951i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Up,
        Down,
        "64.0-8.380480491137582289934898614083i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        Nearest,
        Nearest,
        "32.0-8.3804804911375822899348986140951i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Floor,
        Ceiling,
        "32.61496752284117850796020014406-8.0i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Ceiling,
        Floor,
        "32.614967522841178507960200144107-16.0i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Down,
        Up,
        "32.61496752284117850796020014406-16.0i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Up,
        Down,
        "32.614967522841178507960200144107-8.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        Nearest,
        Nearest,
        "32.614967522841178507960200144107-8.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Floor,
        Ceiling,
        "32.614929-8.3804804911375808i",
        Less,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Ceiling,
        Floor,
        "32.61499-8.3804804911375825i",
        Greater,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Down,
        Up,
        "32.614929-8.3804804911375825i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Up,
        Down,
        "32.61499-8.3804804911375808i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        Nearest,
        Nearest,
        "32.61499-8.3804804911375825i",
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
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("Infinity", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
    test("0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("1.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test("-1.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-1.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.56934+1.81i",
        Greater,
        Less,
    );
    test(
        "-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.56934-1.88i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.262-2.5i",
        Less,
        Less,
    );
    test(
        "-1.0-1.0i",
        10,
        5,
        Nearest,
        Floor,
        "-1.262+2.38i",
        Less,
        Less,
    );
    test("-2.0", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-3.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0+1.0i", 10, 5, Nearest, Floor, "4.922+3.5i", Less, Less);
    test("2.0", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "0.5-0.5i",
        10,
        5,
        Nearest,
        Floor,
        "0.65332-0.62i",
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
        Less,
        Less,
    );
    test("-0.5", 10, 5, Nearest, Floor, "-0.2822", Less, Equal);
    test(
        "3.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.1753+5.75i",
        Less,
        Less,
    );
    test(
        "0.6+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "1.0957+1.0i",
        Greater,
        Less,
    );
    test(
        "-0.4+0.8i",
        10,
        5,
        Nearest,
        Floor,
        "-1.2676+0.422i",
        Greater,
        Less,
    );
    test(
        "2.0-2.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.9570+2.75i",
        Less,
        Less,
    );
    test(
        "-1.5-1.5i",
        10,
        5,
        Nearest,
        Floor,
        "5.4922+13.0i",
        Greater,
        Less,
    );
    test("2.5i", 10, 5, Nearest, Floor, "16.531+27.0i", Less, Less);
    test(
        "-0.0-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "66.875-40.0i",
        Greater,
        Less,
    );
    test("Infinity+1.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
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
        "NaN+NaN*i",
        Equal,
        Equal,
    );
    test(
        "-2.0-Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("2.0i", 10, 5, Nearest, Floor, "1.69+12.5i", Less, Less);
    test("-2.0i", 10, 5, Nearest, Floor, "1.69-13.0i", Less, Less);
    test(
        "0.5+3.0i",
        10,
        5,
        Nearest,
        Floor,
        "42.312-14.0i",
        Greater,
        Less,
    );
    test(
        "-0.5-3.0i",
        10,
        5,
        Nearest,
        Floor,
        "19.469-136.0i",
        Less,
        Less,
    );
    test("1.0+0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "1.4375-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "1.129",
        Greater,
        Equal,
    );
    test("1.46875-0.0i", 10, 5, Nearest, Floor, "1.129", Less, Equal);
    test("1.453125+0.0i", 10, 5, Nearest, Floor, "1.129", Less, Equal);
    test("2.0-0.0i", 10, 5, Nearest, Floor, "1.0", Equal, Equal);
    test(
        "3.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "0.50-4.73e-11i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        Nearest,
        Floor,
        "-4.2285e-21-1.0e-10i",
        Greater,
        Less,
    );
    test("-7.0-0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-0.5+0.0i", 10, 5, Nearest, Floor, "-0.2822", Less, Equal);
    test("-0.5-0.0i", 10, 5, Nearest, Floor, "-0.2822", Less, Equal);
    test(
        "-1.5+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.42334",
        Greater,
        Equal,
    );
    test("-1.625+0.0i", 10, 5, Nearest, Floor, "0.42822", Less, Equal);
    test("-2.25-0.0i", 10, 5, Nearest, Floor, "-0.5742", Less, Equal);
    test(
        "-2.75+0.0i",
        10,
        5,
        Nearest,
        Floor,
        "-0.99512",
        Greater,
        Equal,
    );
    test(
        "-10.0+5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1619e11+9.6e11i",
        Greater,
        Less,
    );
    test(
        "30.0+4.0i",
        10,
        5,
        Nearest,
        Floor,
        "8.2141e-32-1.29e-31i",
        Greater,
        Less,
    );
    test(
        "-30.25+0.125i",
        10,
        5,
        Nearest,
        Floor,
        "-1.1425e32+1.12e32i",
        Less,
        Less,
    );
    test(
        "4.0+30.0i",
        10,
        5,
        Nearest,
        Floor,
        "-2.7735e14-7.39e14i",
        Less,
        Less,
    );
    test(
        "200.0-100.0i",
        10,
        5,
        Nearest,
        Floor,
        "6.2317e-363-4.31e-363i",
        Greater,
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
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("Infinity+4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("Infinity-4.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-2.0+0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test("-7.0+0.0i", 10, 5, Nearest, Floor, "0.0", Equal, Equal);
    test(
        "-10.0-5.0i",
        10,
        5,
        Nearest,
        Floor,
        "-7.1619e11-9.96e11i",
        Greater,
        Less,
    );
    test(
        "4.0+Infinity*i",
        10,
        5,
        Nearest,
        Floor,
        "NaN+NaN*i",
        Equal,
        Equal,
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
    test("3.0-0.0i", 10, 5, Nearest, Floor, "0.50", Equal, Equal);
    test(
        "20.0-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "8.2264e-18",
        Greater,
        Equal,
    );
    test(
        "0.25-0.0i",
        10,
        5,
        Nearest,
        Floor,
        "0.27588",
        Greater,
        Equal,
    );
    test("3.0", 20, 20, Exact, Exact, "0.50", Equal, Equal);
    test("NaN", 20, 20, Exact, Exact, "NaN+NaN*i", Equal, Equal);
    test("-1.0", 20, 20, Exact, Exact, "0.0", Equal, Equal);
    test("Infinity+2.0i", 20, 20, Exact, Exact, "0.0", Equal, Equal);
}

#[test]
fn test_reciprocal_gamma_prec() {
    let test =
        |s, prec_re: u64, prec_im: u64, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
            let x = ComplexBigExponentFloat::from_str(s).unwrap();
            let mut z_1 = x.clone();
            let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_assign(prec_re, prec_im);
            for (z, o_re, o_im) in [
                x.clone().reciprocal_gamma_prec(prec_re, prec_im),
                x.reciprocal_gamma_prec_ref(prec_re, prec_im),
                (z_1, o_re_1, o_im_1),
            ] {
                assert!(z.is_valid());
                assert_eq!(z.to_string(), out);
                assert_eq!(o_re, o_re_out);
                assert_eq!(o_im, o_im_out);
            }
        };
    test("0.33333333-2.7182818i", 1, 1, "32.0-8.0i", Less, Greater);
    test(
        "0.33333333-2.7182818i",
        1,
        100,
        "32.0-8.3804804911375822899348986140951i",
        Less,
        Less,
    );
    test(
        "0.33333333-2.7182818i",
        100,
        1,
        "32.614967522841178507960200144107-8.0i",
        Greater,
        Greater,
    );
    test(
        "0.33333333-2.7182818i",
        20,
        53,
        "32.61499-8.3804804911375825i",
        Greater,
        Less,
    );
    test("NaN", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("1.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity", 10, 5, "0.0", Equal, Equal);
    test("Infinity-0.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-2.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0", 10, 5, "0.0", Equal, Equal);
    test("-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0", 10, 5, "1.0", Equal, Equal);
    test("1.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("-1.0", 10, 5, "0.0", Equal, Equal);
    test("-1.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("1.0i", 10, 5, "-0.56934+1.81i", Greater, Less);
    test("-1.0i", 10, 5, "-0.56934-1.81i", Greater, Greater);
    test("-1.0+1.0i", 10, 5, "-1.262-2.38i", Less, Greater);
    test("-1.0-1.0i", 10, 5, "-1.262+2.38i", Less, Less);
    test("-2.0", 10, 5, "0.0", Equal, Equal);
    test("-2.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-3.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-2.0+1.0i", 10, 5, "4.922+3.5i", Less, Less);
    test("2.0", 10, 5, "1.0", Equal, Equal);
    test("0.5-0.5i", 10, 5, "0.65332-0.62i", Less, Less);
    test(
        "1.0e-30-1.0e-30i",
        10,
        5,
        "9.984e-31-9.9e-31i",
        Less,
        Greater,
    );
    test("-0.5", 10, 5, "-0.2822", Less, Equal);
    test("3.0+4.0i", 10, 5, "0.1753+5.75i", Less, Less);
    test("0.6+0.8i", 10, 5, "1.0957+1.0i", Greater, Less);
    test("-0.4+0.8i", 10, 5, "-1.2676+0.422i", Greater, Less);
    test("2.0-2.0i", 10, 5, "0.9570+2.75i", Less, Less);
    test("-1.5-1.5i", 10, 5, "5.4922+13.0i", Greater, Less);
    test("2.5i", 10, 5, "16.531+27.0i", Less, Less);
    test("-0.0-3.0i", 10, 5, "66.875-38.0i", Greater, Greater);
    test("Infinity+1.0i", 10, 5, "0.0", Equal, Equal);
    test("-Infinity-1.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-2.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0i", 10, 5, "1.69+13.0i", Less, Greater);
    test("-2.0i", 10, 5, "1.69-13.0i", Less, Less);
    test("0.5+3.0i", 10, 5, "42.312-13.5i", Greater, Greater);
    test("-0.5-3.0i", 10, 5, "19.469-136.0i", Less, Less);
    test("1.0+0.0i", 10, 5, "1.0", Equal, Equal);
    test("1.4375-0.0i", 10, 5, "1.129", Greater, Equal);
    test("1.46875-0.0i", 10, 5, "1.129", Less, Equal);
    test("1.453125+0.0i", 10, 5, "1.129", Less, Equal);
    test("2.0-0.0i", 10, 5, "1.0", Equal, Equal);
    test("3.0+1.0e-10i", 10, 5, "0.50-4.55e-11i", Greater, Greater);
    test(
        "-1.0+1.0e-10i",
        10,
        5,
        "-4.2285e-21-1.0e-10i",
        Greater,
        Less,
    );
    test("-7.0-0.0i", 10, 5, "0.0", Equal, Equal);
    test("-0.5+0.0i", 10, 5, "-0.2822", Less, Equal);
    test("-0.5-0.0i", 10, 5, "-0.2822", Less, Equal);
    test("-1.5+0.0i", 10, 5, "0.42334", Greater, Equal);
    test("-1.625+0.0i", 10, 5, "0.42822", Less, Equal);
    test("-2.25-0.0i", 10, 5, "-0.5742", Less, Equal);
    test("-2.75+0.0i", 10, 5, "-0.99512", Greater, Equal);
    test("-10.0+5.0i", 10, 5, "-7.1619e11+9.96e11i", Greater, Greater);
    test("30.0+4.0i", 10, 5, "8.2141e-32-1.2e-31i", Greater, Greater);
    test("-30.25+0.125i", 10, 5, "-1.1425e32+1.17e32i", Less, Greater);
    test("4.0+30.0i", 10, 5, "-2.7735e14-7.39e14i", Less, Less);
    test(
        "200.0-100.0i",
        10,
        5,
        "6.2317e-363-4.08e-363i",
        Greater,
        Greater,
    );
    test("-Infinity+4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("4.0-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity-Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("2.0+NaN*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("NaN+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("Infinity+4.0i", 10, 5, "0.0", Equal, Equal);
    test("Infinity-4.0i", 10, 5, "0.0", Equal, Equal);
    test("-2.0+0.0i", 10, 5, "0.0", Equal, Equal);
    test("-7.0+0.0i", 10, 5, "0.0", Equal, Equal);
    test("-10.0-5.0i", 10, 5, "-7.1619e11-9.96e11i", Greater, Less);
    test("4.0+Infinity*i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity-4.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("-Infinity+0.0i", 10, 5, "NaN+NaN*i", Equal, Equal);
    test("3.0-0.0i", 10, 5, "0.50", Equal, Equal);
    test("20.0-0.0i", 10, 5, "8.2264e-18", Greater, Equal);
    test("0.25-0.0i", 10, 5, "0.27588", Greater, Equal);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(0, 10, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(10, 0, Floor, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_3() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_3() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(5, 5, Exact, Floor);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_ref_fail_4() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_ref(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_round_assign_fail_4() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_round_assign(5, 5, Floor, Exact);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_ref_fail_1() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_ref(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_assign_fail_1() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_assign(0, 10);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_ref_fail_2() {
    let x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_ref(10, 0);
}

#[test]
#[should_panic]
fn reciprocal_gamma_prec_assign_fail_2() {
    let mut x = ComplexBigExponentFloat::from_str("0.33333333-2.7182818i").unwrap();
    x.reciprocal_gamma_prec_assign(10, 0);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_prec_round_helper(
    (x, prec_re, prec_im, rm_re, rm_im): (
        ComplexBigExponentFloat,
        u64,
        u64,
        RoundingMode,
        RoundingMode,
    ),
) {
    let (z, o_re, o_im) = x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, rm_re, rm_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_round_assign(prec_re, prec_im, rm_re, rm_im);
    for (z_alt, o_re_alt, o_im_alt) in [
        x.clone()
            .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im),
        (z_1, o_re_1, o_im_1),
    ] {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    if !z.real.is_nan() {
        // - f(conj(x)) = conj(f(x))
        let (z_alt, o_re_alt, o_im_alt) = (&x)
            .conjugate()
            .reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, -rm_im);
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&(&z).conjugate())
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im.reverse());
    }
    if x.imaginary == 0u32 {
        // - the real part agrees with the real function on the real axis
        let (y, o) = x.real.reciprocal_gamma_prec_round_ref(prec_re, rm_re);
        assert_eq!(o_re, o);
        assert_eq!(z.real.is_nan(), y.is_nan());
        if !y.is_nan() {
            assert_eq!(z.real, y);
        }
        if !y.is_nan() {
            assert_eq!(z.imaginary, 0u32);
            assert_eq!(o_im, Equal);
        }
    }
}

#[test]
fn reciprocal_gamma_prec_round_properties() {
    complex_big_exponent_float_reciprocal_gamma_part_precs_and_rms_gen()
        .test_properties(reciprocal_gamma_prec_round_helper);
}

#[allow(clippy::needless_pass_by_value)]
fn reciprocal_gamma_prec_helper((x, prec_re, prec_im): (ComplexBigExponentFloat, u64, u64)) {
    let (z, o_re, o_im) = x.reciprocal_gamma_prec_ref(prec_re, prec_im);
    assert!(z.is_valid());
    let mut z_1 = x.clone();
    let (o_re_1, o_im_1) = z_1.reciprocal_gamma_prec_assign(prec_re, prec_im);
    for (z_alt, o_re_alt, o_im_alt) in
        [x.clone().reciprocal_gamma_prec(prec_re, prec_im), (z_1, o_re_1, o_im_1)]
    {
        assert_eq!(
            ComparableComplexBigExponentFloatRef(&z_alt),
            ComparableComplexBigExponentFloatRef(&z)
        );
        assert_eq!(o_re_alt, o_re);
        assert_eq!(o_im_alt, o_im);
    }
    let (z_alt, o_re_alt, o_im_alt) =
        x.reciprocal_gamma_prec_round_ref(prec_re, prec_im, Nearest, Nearest);
    assert_eq!(
        ComparableComplexBigExponentFloatRef(&z_alt),
        ComparableComplexBigExponentFloatRef(&z)
    );
    assert_eq!(o_re_alt, o_re);
    assert_eq!(o_im_alt, o_im);
}

#[test]
fn reciprocal_gamma_prec_properties() {
    complex_big_exponent_float_part_precs_gen_var_2().test_properties(reciprocal_gamma_prec_helper);
}

// Inputs whose parts are huge or tiny, or have very different sizes, so that a part of the result
// may be extremely close to a number with few bits.
#[test]
fn reciprocal_gamma_extreme() {
    let test = |s, rm_re, rm_im, out: &str, o_re_out: Ordering, o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_gamma_prec_round(5, 10, rm_re, rm_im);
        // Azurite takes too long for some of the inputs that are very large.
        if !s.contains("E+") {
            oracle_row!(
                "azurite",
                "az_complex_big_exponent_float",
                "({:#x}).reciprocal_gamma_prec_round(5, 10, {rm_re}, {rm_im}) = ({z:#x}, {o_re:?}, \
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
        "-1.0E-10000000000000000000000",
        Floor,
        Ceiling,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Ceiling,
        Floor,
        "-f.8E-10000000000000000000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Down,
        Up,
        "-f.8E-10000000000000000000001",
        Greater,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Up,
        Down,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "-1.0E-10000000000000000000000",
        Nearest,
        Nearest,
        "-1.0E-10000000000000000000000",
        Less,
        Equal,
    );
    test(
        "1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-9.8E-20000000000000000000001+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-9.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Down,
        Up,
        "-9.0E-20000000000000000000001+1.008E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000i",
        Up,
        Down,
        "-9.8E-20000000000000000000001+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-9.0E-20000000000000000000001+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-10000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-10000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Floor,
        Ceiling,
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Ceiling,
        Floor,
        "-2.eE-10000000000000000000000+f.fcE-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Down,
        Up,
        "-2.eE-10000000000000000000000+1.0E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Up,
        Down,
        "-3.0E-10000000000000000000000+f.fcE-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Nearest,
        Nearest,
        "-3.0E-10000000000000000000000+1.0E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "f.8E-10000000000000000000002-7.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.0E-10000000000000000000001-7.02E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Down,
        Up,
        "f.8E-10000000000000000000002-7.02E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Up,
        Down,
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-10000000000000000000001-7.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0+9.4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1+9.3cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0+9.4E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1+9.3cE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0+9.3cE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0-6.c2E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1-6.c4E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0-6.c4E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1-6.c2E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "2.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0-6.c4E-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.0058+a.a8E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.005c+a.a4E-10000000000000000000003i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.0058+a.a8E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.005c+a.a4E-10000000000000000000003i",
        Greater,
        Less,
    );
    test(
        "7.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.005c+a.a8E-10000000000000000000003i",
        Greater,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-7.0E-20000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-6.cE-20000000000000000000001-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-6.cE-20000000000000000000001-1.008E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-7.0E-20000000000000000000001-1.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-6.cE-20000000000000000000001-1.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-3.eE-20000000000000000000000-3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-3.cE-20000000000000000000000-3.01E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-3.cE-20000000000000000000000-3.01E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-3.eE-20000000000000000000000-3.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-1.0+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-3.cE-20000000000000000000000-3.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.dE-20000000000000000000000-2.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.eE-20000000000000000000000-2.01E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.dE-20000000000000000000000-2.01E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.eE-20000000000000000000000-2.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-2.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.eE-20000000000000000000000-2.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-7.cE-20000000000000000000000-6.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-7.8E-20000000000000000000000-6.02E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-7.8E-20000000000000000000000-6.02E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-7.cE-20000000000000000000000-6.0E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "-3.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-7.8E-20000000000000000000000-6.0E-10000000000000000000000i",
        Greater,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.9+1.1cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.98+1.1b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.9+1.1cE-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.98+1.1b8E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.9+1.1b8E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-0.4c+2.a3E-10000000000000000000002i",
        Less,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-0.48+2.a2E-10000000000000000000002i",
        Greater,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Down,
        Up,
        "-0.48+2.a3E-10000000000000000000002i",
        Greater,
        Greater,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Up,
        Down,
        "-0.4c+2.a2E-10000000000000000000002i",
        Less,
        Less,
    );
    test(
        "-0.8+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-0.48+2.a3E-10000000000000000000002i",
        Greater,
        Greater,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.1E+3+2.45E-9999999999999999999997i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.2E+3+2.44E-9999999999999999999997i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.1E+3+2.45E-9999999999999999999997i",
        Less,
        Greater,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.2E+3+2.44E-9999999999999999999997i",
        Greater,
        Less,
    );
    test(
        "-7.8-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.1E+3+2.45E-9999999999999999999997i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2-7.84E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.3-7.86E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.2-7.86E-10000000000000000000014i",
        Less,
        Less,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.3-7.84E-10000000000000000000014i",
        Greater,
        Greater,
    );
    test(
        "1.762d86356be3f-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2-7.84E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.2+9.f8E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.3+9.f4E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.2+9.f8E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.3+9.f4E-10000000000000000000014i",
        Greater,
        Less,
    );
    test(
        "1.762d86356be4-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.2+9.f8E-10000000000000000000014i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Floor,
        Ceiling,
        "-0.98+1.d5i",
        Less,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Ceiling,
        Floor,
        "-0.9+1.d48i",
        Greater,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Down,
        Up,
        "-0.9+1.d5i",
        Greater,
        Greater,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Up,
        Down,
        "-0.98+1.d48i",
        Less,
        Less,
    );
    test(
        "1.0E-10000000000000000000000+1.0i",
        Nearest,
        Nearest,
        "-0.9+1.d48i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Floor,
        Ceiling,
        "4.0E-6+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Ceiling,
        Floor,
        "4.4E-6+4.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Down,
        Up,
        "4.0E-6+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004+0.000004i",
        Up,
        Down,
        "4.4E-6+4.0E-6i",
        Greater,
        Less,
    );
    test(
        "0.000004+0.000004i",
        Nearest,
        Nearest,
        "4.0E-6+4.0E-6i",
        Less,
        Less,
    );
    test(
        "0.000004i",
        Floor,
        Ceiling,
        "-9.8E-12+4.02E-6i",
        Less,
        Greater,
    );
    test(
        "0.000004i",
        Ceiling,
        Floor,
        "-9.0E-12+4.0E-6i",
        Greater,
        Less,
    );
    test("0.000004i", Down, Up, "-9.0E-12+4.02E-6i", Greater, Greater);
    test("0.000004i", Up, Down, "-9.8E-12+4.0E-6i", Less, Less);
    test(
        "0.000004i",
        Nearest,
        Nearest,
        "-9.0E-12+4.0E-6i",
        Greater,
        Less,
    );
    test("1.0E-10+1.0i", Floor, Ceiling, "-0.98+1.d5i", Less, Greater);
    test("1.0E-10+1.0i", Ceiling, Floor, "-0.9+1.d48i", Greater, Less);
    test("1.0E-10+1.0i", Down, Up, "-0.9+1.d5i", Greater, Greater);
    test("1.0E-10+1.0i", Up, Down, "-0.98+1.d48i", Less, Less);
    test(
        "1.0E-10+1.0i",
        Nearest,
        Nearest,
        "-0.9+1.d48i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "6.4E-23742488571102420734714035-1.5f8E-23752488571102420734714033i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "6.8E-23742488571102420734714035-1.6E-23752488571102420734714033i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Down,
        Up,
        "6.4E-23742488571102420734714035-1.6E-23752488571102420734714033i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Up,
        Down,
        "6.8E-23742488571102420734714035-1.5f8E-23752488571102420734714033i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "6.4E-23742488571102420734714035-1.5f8E-23752488571102420734714033i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Floor,
        Ceiling,
        "7.4E-23742488571051660415586655-9.4E-23742488571051660415586655i",
        Less,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Ceiling,
        Floor,
        "7.8E-23742488571051660415586655-9.44E-23742488571051660415586655i",
        Greater,
        Less,
    );
    test(
        "1.0E+20+1.0E+16i",
        Down,
        Up,
        "7.4E-23742488571051660415586655-9.44E-23742488571051660415586655i",
        Less,
        Less,
    );
    test(
        "1.0E+20+1.0E+16i",
        Up,
        Down,
        "7.8E-23742488571051660415586655-9.4E-23742488571051660415586655i",
        Greater,
        Greater,
    );
    test(
        "1.0E+20+1.0E+16i",
        Nearest,
        Nearest,
        "7.8E-23742488571051660415586655-9.44E-23742488571051660415586655i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Floor,
        Ceiling,
        "-f.0E+23742551276111267488837149+7.6E+23742551276111267488837149i",
        Less,
        Greater,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Ceiling,
        Floor,
        "-e.8E+23742551276111267488837149+7.5eE+23742551276111267488837149i",
        Greater,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Down,
        Up,
        "-e.8E+23742551276111267488837149+7.6E+23742551276111267488837149i",
        Greater,
        Greater,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Up,
        Down,
        "-f.0E+23742551276111267488837149+7.5eE+23742551276111267488837149i",
        Less,
        Less,
    );
    test(
        "-1.0E+20+3.0E+16i",
        Nearest,
        Nearest,
        "-e.8E+23742551276111267488837149+7.6E+23742551276111267488837149i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Floor,
        Ceiling,
        "9.8E+684910899905889650777275-1.43E+684910899905889650777276i",
        Less,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Ceiling,
        Floor,
        "a.0E+684910899905889650777275-1.438E+684910899905889650777276i",
        Greater,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        Down,
        Up,
        "9.8E+684910899905889650777275-1.438E+684910899905889650777276i",
        Less,
        Less,
    );
    test(
        "1.0+1.0E+20i",
        Up,
        Down,
        "a.0E+684910899905889650777275-1.43E+684910899905889650777276i",
        Greater,
        Greater,
    );
    test(
        "1.0+1.0E+20i",
        Nearest,
        Nearest,
        "a.0E+684910899905889650777275-1.438E+684910899905889650777276i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Floor,
        Ceiling,
        "-2.eE-247464797323055627753497350+1.7E-247464797323055627753497350i",
        Less,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Ceiling,
        Floor,
        "-2.cE-247464797323055627753497350+1.6f8E-247464797323055627753497350i",
        Greater,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Down,
        Up,
        "-2.cE-247464797323055627753497350+1.7E-247464797323055627753497350i",
        Greater,
        Greater,
    );
    test(
        "a.0E+20+3.0i",
        Up,
        Down,
        "-2.eE-247464797323055627753497350+1.6f8E-247464797323055627753497350i",
        Less,
        Less,
    );
    test(
        "a.0E+20+3.0i",
        Nearest,
        Nearest,
        "-2.cE-247464797323055627753497350+1.6f8E-247464797323055627753497350i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Floor,
        Ceiling,
        "-d.8E+285745719+3.83E+285745719i",
        Less,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Ceiling,
        Floor,
        "-d.0E+285745719+3.82E+285745719i",
        Greater,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Down,
        Up,
        "-d.0E+285745719+3.83E+285745719i",
        Greater,
        Greater,
    );
    test(
        "1.0E+7+1.0E+8i",
        Up,
        Down,
        "-d.8E+285745719+3.82E+285745719i",
        Less,
        Less,
    );
    test(
        "1.0E+7+1.0E+8i",
        Nearest,
        Nearest,
        "-d.8E+285745719+3.82E+285745719i",
        Less,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-5000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Down,
        Up,
        "1.0E-5000000000000000000000+1.008E-10000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Up,
        Down,
        "1.1E-5000000000000000000000+1.0E-10000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+1.0E-10000000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Floor,
        Ceiling,
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000-7.02E-10000000000000000000003i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Down,
        Up,
        "1.0E-5000000000000000000000-7.02E-10000000000000000000003i",
        Less,
        Less,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Up,
        Down,
        "1.1E-5000000000000000000000-7.0E-10000000000000000000003i",
        Greater,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000-7.0E-10000000000000000000003i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-5000000000000000000000+1.008E-7500000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000+1.0E-7500000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Down,
        Up,
        "1.0E-5000000000000000000000+1.008E-7500000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Up,
        Down,
        "1.1E-5000000000000000000000+1.0E-7500000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+1.0E-7500000000000000000000i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Floor,
        Ceiling,
        "1.0E-10+1.008E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Ceiling,
        Floor,
        "1.1E-10+1.0E-20i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Down,
        Up,
        "1.0E-10+1.008E-20i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-20i",
        Up,
        Down,
        "1.1E-10+1.0E-20i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-20i",
        Nearest,
        Nearest,
        "1.0E-10+1.0E-20i",
        Less,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Floor,
        Ceiling,
        "1.0E-10+1.008E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Ceiling,
        Floor,
        "1.1E-10+1.0E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Down,
        Up,
        "1.0E-10+1.008E-18i",
        Less,
        Greater,
    );
    test(
        "1.0E-10+1.0E-18i",
        Up,
        Down,
        "1.1E-10+1.0E-18i",
        Greater,
        Less,
    );
    test(
        "1.0E-10+1.0E-18i",
        Nearest,
        Nearest,
        "1.0E-10+1.0E-18i",
        Less,
        Less,
    );
    test(
        "3.0-1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.7c+7.62E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0-1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.8+7.6E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0-1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.7c+7.62E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "3.0-1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.8+7.6E-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "3.0-1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.8+7.62E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "0.2a-3.59E-10000000000000000000001i",
        Less,
        Greater,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "0.2c-3.5aE-10000000000000000000001i",
        Greater,
        Less,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "0.2a-3.5aE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "0.2c-3.59E-10000000000000000000001i",
        Greater,
        Greater,
    );
    test(
        "4.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "0.2a-3.5aE-10000000000000000000001i",
        Less,
        Less,
    );
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "5.4E-19999999999999999999998+2.dE-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "5.8E-19999999999999999999998+2.cfE-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Down,
        Up,
        "5.4E-19999999999999999999998+2.dE-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Up,
        Down,
        "5.8E-19999999999999999999998+2.cfE-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-6.0+1.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "5.4E-19999999999999999999998+2.dE-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Floor,
        Ceiling,
        "-7.4E-19999999999999999999998-1.68E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Ceiling,
        Floor,
        "-7.0E-19999999999999999999998-1.688E-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Down,
        Up,
        "-7.0E-19999999999999999999998-1.688E-9999999999999999999998i",
        Greater,
        Less,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Up,
        Down,
        "-7.4E-19999999999999999999998-1.68E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "-5.0+3.0E-10000000000000000000000i",
        Nearest,
        Nearest,
        "-7.4E-19999999999999999999998-1.68E-9999999999999999999998i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Floor,
        Ceiling,
        "1.0E-5000000000000000000000+1.008E-6000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Ceiling,
        Floor,
        "1.1E-5000000000000000000000+1.0E-6000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Down,
        Up,
        "1.0E-5000000000000000000000+1.008E-6000000000000000000000i",
        Less,
        Greater,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Up,
        Down,
        "1.1E-5000000000000000000000+1.0E-6000000000000000000000i",
        Greater,
        Less,
    );
    test(
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Nearest,
        Nearest,
        "1.0E-5000000000000000000000+1.0E-6000000000000000000000i",
        Less,
        Less,
    );
}

// Inputs that reach each branch of the computation.
#[test]
fn reciprocal_gamma_branches() {
    let test = |s,
                prec_re: u64,
                prec_im: u64,
                rm_re,
                rm_im,
                out: &str,
                o_re_out: Ordering,
                o_im_out: Ordering| {
        let x = ComplexBigExponentFloat::from_string_base(16, s).unwrap();
        let (z, o_re, o_im) = x.reciprocal_gamma_prec_round(prec_re, prec_im, rm_re, rm_im);
        oracle_row!(
            "azurite",
            "az_complex_big_exponent_float",
            "({:#x}).reciprocal_gamma_prec_round({prec_re}, {prec_im}, {rm_re}, {rm_im}) = (\
            {z:#x}, {o_re:?}, {o_im:?})",
            ComplexBigExponentFloat::from_string_base(16, s).unwrap()
        );
        assert!(z.is_valid());
        assert_eq!(z.to_string_base(16), out);
        assert_eq!(o_re, o_re_out);
        assert_eq!(o_im, o_im_out);
    };
    // - the real part of the argument is 1, 2, or 3, but the imaginary part isn't very small
    test("1.0+0.04i", 10, 10, Floor, Floor, "1.0+0.024fi", Less, Less);
    test(
        "1.0+0.04i",
        10,
        10,
        Ceiling,
        Ceiling,
        "1.008+0.025i",
        Greater,
        Greater,
    );
    test(
        "1.0+0.04i",
        10,
        10,
        Nearest,
        Nearest,
        "1.0+0.024fi",
        Less,
        Less,
    );
    test(
        "1.0+0.04i",
        20,
        20,
        Floor,
        Floor,
        "1.000a6+0.024f144i",
        Less,
        Less,
    );
    test(
        "1.0+0.04i",
        20,
        20,
        Ceiling,
        Ceiling,
        "1.000a8+0.024f148i",
        Greater,
        Greater,
    );
    test(
        "1.0+0.04i",
        20,
        20,
        Nearest,
        Nearest,
        "1.000a8+0.024f144i",
        Greater,
        Less,
    );
    test(
        "2.0+0.04i",
        20,
        20,
        Floor,
        Floor,
        "1.0003a-0.01b0faai",
        Less,
        Less,
    );
    test(
        "2.0+0.04i",
        20,
        20,
        Ceiling,
        Ceiling,
        "1.0003c-0.01b0fa8i",
        Greater,
        Greater,
    );
    test(
        "2.0+0.04i",
        20,
        20,
        Nearest,
        Nearest,
        "1.0003c-0.01b0faai",
        Greater,
        Less,
    );
    test(
        "3.0+0.04i",
        20,
        20,
        Floor,
        Floor,
        "0.7ffe28-0.01d879ci",
        Less,
        Less,
    );
    test(
        "3.0+0.04i",
        20,
        20,
        Ceiling,
        Ceiling,
        "0.7ffe3-0.01d879ai",
        Greater,
        Greater,
    );
    test(
        "3.0+0.04i",
        20,
        20,
        Nearest,
        Nearest,
        "0.7ffe3-0.01d879ai",
        Greater,
        Greater,
    );
    // - the argument is close to 0, but the precision is high
    test(
        "0.00001+0.000008i",
        50,
        50,
        Floor,
        Floor,
        "0.00001000006ed34b48+8.000093c45974E-6i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000008i",
        50,
        50,
        Ceiling,
        Ceiling,
        "0.00001000006ed34b5+8.000093c45978E-6i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000008i",
        50,
        50,
        Nearest,
        Nearest,
        "0.00001000006ed34b48+8.000093c45974E-6i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000008i",
        70,
        70,
        Floor,
        Floor,
        "0.00001000006ed34b4affc88+8.000093c4597595decE-6i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000008i",
        70,
        70,
        Ceiling,
        Ceiling,
        "0.00001000006ed34b4affc9+8.000093c4597595dfE-6i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000008i",
        70,
        70,
        Nearest,
        Nearest,
        "0.00001000006ed34b4affc9+8.000093c4597595dfE-6i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000008i",
        100,
        100,
        Floor,
        Floor,
        "0.00001000006ed34b4affc8fca5dcf4+8.000093c4597595defd155084E-6i",
        Less,
        Less,
    );
    test(
        "0.00001+0.000008i",
        100,
        100,
        Ceiling,
        Ceiling,
        "0.00001000006ed34b4affc8fca5dcf6+8.000093c4597595defd155085E-6i",
        Greater,
        Greater,
    );
    test(
        "0.00001+0.000008i",
        100,
        100,
        Nearest,
        Nearest,
        "0.00001000006ed34b4affc8fca5dcf6+8.000093c4597595defd155085E-6i",
        Greater,
        Greater,
    );
    test(
        "-0.000003+0.000001i",
        70,
        70,
        Floor,
        Floor,
        "-2.fffffb61dcb515c94E-6+f.ffffc89657f9d879cE-7i",
        Less,
        Less,
    );
    test(
        "-0.000003+0.000001i",
        70,
        70,
        Ceiling,
        Ceiling,
        "-2.fffffb61dcb515c93E-6+f.ffffc89657f9d87aE-7i",
        Greater,
        Greater,
    );
    test(
        "-0.000003+0.000001i",
        70,
        70,
        Nearest,
        Nearest,
        "-2.fffffb61dcb515c94E-6+f.ffffc89657f9d879cE-7i",
        Less,
        Less,
    );
    test(
        "-0.000003+0.000001i",
        100,
        100,
        Floor,
        Floor,
        "-2.fffffb61dcb515c93993bfe24E-6+f.ffffc89657f9d879d6379bfeE-7i",
        Less,
        Less,
    );
    test(
        "-0.000003+0.000001i",
        100,
        100,
        Ceiling,
        Ceiling,
        "-2.fffffb61dcb515c93993bfe2E-6+f.ffffc89657f9d879d6379bffE-7i",
        Greater,
        Greater,
    );
    test(
        "-0.000003+0.000001i",
        100,
        100,
        Nearest,
        Nearest,
        "-2.fffffb61dcb515c93993bfe24E-6+f.ffffc89657f9d879d6379bfeE-7i",
        Less,
        Less,
    );
    // - the argument is close to a negative integer, but the precision is high
    test(
        "-2.0+0.00001i",
        50,
        50,
        Floor,
        Floor,
        "1.d87730390714E-10+0.0000200000000020bi",
        Less,
        Less,
    );
    test(
        "-2.0+0.00001i",
        50,
        50,
        Ceiling,
        Ceiling,
        "1.d877303907148E-10+0.0000200000000020ci",
        Greater,
        Greater,
    );
    test(
        "-2.0+0.00001i",
        50,
        50,
        Nearest,
        Nearest,
        "1.d877303907148E-10+0.0000200000000020bi",
        Greater,
        Less,
    );
    test(
        "-2.0+0.00001i",
        100,
        100,
        Floor,
        Floor,
        "1.d877303907146a9fea66d60baE-10+0.0000200000000020b1c77d12882d2ci",
        Less,
        Less,
    );
    test(
        "-2.0+0.00001i",
        100,
        100,
        Ceiling,
        Ceiling,
        "1.d877303907146a9fea66d60bcE-10+0.0000200000000020b1c77d12882d3i",
        Greater,
        Greater,
    );
    test(
        "-2.0+0.00001i",
        100,
        100,
        Nearest,
        Nearest,
        "1.d877303907146a9fea66d60baE-10+0.0000200000000020b1c77d12882d2ci",
        Less,
        Less,
    );
    test(
        "-7.0+0.000001i",
        50,
        50,
        Floor,
        Floor,
        "-2.7aed542b145aE-9-0.0013affffffffff8i",
        Less,
        Less,
    );
    test(
        "-7.0+0.000001i",
        50,
        50,
        Ceiling,
        Ceiling,
        "-2.7aed542b1459E-9-0.0013affffffffffi",
        Greater,
        Greater,
    );
    test(
        "-7.0+0.000001i",
        50,
        50,
        Nearest,
        Nearest,
        "-2.7aed542b145aE-9-0.0013affffffffff8i",
        Less,
        Less,
    );
    test(
        "-7.0+0.000001i",
        100,
        100,
        Floor,
        Floor,
        "-2.7aed542b1459b77d4645d911cE-9-0.0013affffffffff714ae06ad84e4i",
        Less,
        Less,
    );
    test(
        "-7.0+0.000001i",
        100,
        100,
        Ceiling,
        Ceiling,
        "-2.7aed542b1459b77d4645d9118E-9-0.0013affffffffff714ae06ad84e2i",
        Greater,
        Greater,
    );
    test(
        "-7.0+0.000001i",
        100,
        100,
        Nearest,
        Nearest,
        "-2.7aed542b1459b77d4645d9118E-9-0.0013affffffffff714ae06ad84e4i",
        Greater,
        Less,
    );
}
